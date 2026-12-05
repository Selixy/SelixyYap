use std::{
    collections::VecDeque,
    fmt,
    time::{Duration, Instant},
};

use crate::rtp::Reception;

pub const FLOOR: u64 = 500_000;
const START: u64 = 2_500_000;
const QUEUING: Duration = Duration::from_millis(60);
const QUEUING_REPORTS: u32 = 2;
const NEAR: Duration = Duration::from_millis(25);
const LOSSY: u8 = 26;
const SOME_LOSS: u8 = 5;
const BACK_OFF: u64 = 85;
const RAMP: u64 = 8;
const NEAR_CAPACITY: u64 = 80;
const PAST_CAPACITY: u64 = 115;
const HEADROOM: u64 = 150;
const SENDING: Duration = Duration::from_millis(500);
const SLICE: Duration = Duration::from_millis(50);
const RECEIVING: Duration = Duration::from_millis(400);
const UNLIKELY: u64 = 4;
const HOLD: Duration = Duration::from_secs(3);
const BASELINE: Duration = Duration::from_secs(60);

pub fn start(cap: u64) -> u64 {
    cap.clamp(FLOOR, START)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Ramp,
    Queuing,
    Loss,
    Cap,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ramp => "the round trip stayed short",
            Self::Queuing => "the round trip grew: the uplink is queuing",
            Self::Loss => "packets were lost",
            Self::Cap => "the cap or Discord's estimate is lower",
        })
    }
}

struct Slice {
    at: Instant,
    bytes: u64,
    packets: u64,
}

#[derive(Clone, Copy)]
struct Received {
    at: Instant,
    highest: u32,
    lost: u32,
}

pub struct Controller {
    target: u64,
    cap: u64,
    estimate: Option<u64>,
    trips: VecDeque<(Instant, Duration)>,
    queuing: u32,
    held: Option<Instant>,
    capacity: Option<u64>,
    slices: VecDeque<Slice>,
    first: Option<Instant>,
    counted: Option<Received>,
    received: Option<u64>,
}

impl Controller {
    pub fn new(cap: u64) -> Self {
        Self {
            target: start(cap),
            cap,
            estimate: None,
            trips: VecDeque::new(),
            queuing: 0,
            held: None,
            capacity: None,
            slices: VecDeque::new(),
            first: None,
            counted: None,
            received: None,
        }
    }

    pub fn sent(&mut self, now: Instant, bytes: usize) {
        self.forget_sent(now);
        self.first.get_or_insert(now);
        match self.slices.back_mut() {
            Some(slice) if now.duration_since(slice.at) < SLICE => {
                slice.bytes += bytes as u64;
                slice.packets += 1;
            }
            _ => self.slices.push_back(Slice {
                at: now,
                bytes: bytes as u64,
                packets: 1,
            }),
        }
    }

    fn forget_sent(&mut self, now: Instant) {
        while self
            .slices
            .front()
            .is_some_and(|slice| now.duration_since(slice.at) >= SENDING)
        {
            self.slices.pop_front();
        }
    }

    pub fn sending(&self, now: Instant) -> Option<u64> {
        let first = self.first?;
        if now.duration_since(first) < SENDING {
            return None;
        }
        let bytes: u64 = self
            .slices
            .iter()
            .filter(|slice| now.duration_since(slice.at) < SENDING)
            .map(|slice| slice.bytes)
            .sum();
        Some(bytes * 8 * 1000 / SENDING.as_millis() as u64)
    }

    fn packet_size(&self) -> Option<u64> {
        let (bytes, packets) = self.slices.iter().fold((0, 0), |(bytes, packets), slice| {
            (bytes + slice.bytes, packets + slice.packets)
        });
        (packets > 0).then(|| bytes / packets)
    }

    pub fn received(&self) -> Option<u64> {
        self.received
    }

    pub fn target(&self) -> u64 {
        self.target
    }

    pub fn baseline(&self) -> Option<Duration> {
        self.trips.iter().map(|&(_, trip)| trip).min()
    }

    fn limit(&self) -> u64 {
        self.estimate
            .map_or(self.cap, |estimate| estimate.min(self.cap))
            .max(FLOOR)
    }

    fn clamp(&mut self) -> Option<Reason> {
        let limit = self.limit();
        (self.target > limit).then(|| {
            self.target = limit;
            Reason::Cap
        })
    }

    pub fn set_cap(&mut self, cap: u64) -> Option<Reason> {
        self.cap = cap;
        self.clamp()
    }

    pub fn set_estimate(&mut self, estimate: u64) -> Option<Reason> {
        self.estimate = Some(estimate);
        self.clamp()
    }

    fn count_received(&mut self, now: Instant, reception: &Reception) {
        let this = Received {
            at: now,
            highest: reception.highest,
            lost: reception.lost,
        };
        let Some(from) = self.counted else {
            self.counted = Some(this);
            return;
        };
        let elapsed = now.duration_since(from.at);
        if elapsed < RECEIVING {
            return;
        }
        self.counted = Some(this);
        let lost = i64::from(((this.lost.wrapping_sub(from.lost) << 8) as i32) >> 8);
        let arrived = (i64::from(this.highest.wrapping_sub(from.highest)) - lost).max(0) as u64;
        self.received = self
            .packet_size()
            .map(|size| arrived * size * 8 * 1000 / elapsed.as_millis() as u64)
            .filter(|&received| received <= self.cap * UNLIKELY);
    }

    pub fn report(
        &mut self,
        now: Instant,
        trip: Option<Duration>,
        reception: &Reception,
    ) -> Option<Reason> {
        self.forget_sent(now);
        self.count_received(now, reception);
        if let Some(trip) = trip {
            self.trips.push_back((now, trip));
            while self
                .trips
                .front()
                .is_some_and(|&(at, _)| now.duration_since(at) > BASELINE)
            {
                self.trips.pop_front();
            }
        }
        let baseline = self.baseline();
        let over = trip.zip(baseline).map(|(trip, baseline)| trip - baseline);
        if over.is_some_and(|over| over > QUEUING) {
            self.queuing += 1;
        } else if trip.is_some() {
            self.queuing = 0;
        }
        let fraction_lost = reception.fraction_lost;
        let drop = if fraction_lost > LOSSY {
            Some(Reason::Loss)
        } else if self.queuing >= QUEUING_REPORTS {
            Some(Reason::Queuing)
        } else {
            None
        };
        if let Some(reason) = drop {
            self.queuing = 0;
            self.held = Some(now + HOLD);
            let carried = self
                .received
                .or(self.sending(now))
                .map_or(self.target, |carried| carried.min(self.target));
            self.capacity = Some(carried);
            let lower = (carried * BACK_OFF / 100).max(FLOOR);
            return (lower < self.target).then(|| {
                self.target = lower;
                reason
            });
        }
        let held = self.held.is_some_and(|until| now < until);
        if held || fraction_lost > SOME_LOSS || !over.is_some_and(|over| over <= NEAR) {
            return None;
        }
        let sending = self.sending(now)?;
        if self
            .capacity
            .is_some_and(|capacity| self.target > capacity * PAST_CAPACITY / 100)
        {
            self.capacity = None;
        }
        let step = match self.capacity {
            Some(capacity) if self.target >= capacity * NEAR_CAPACITY / 100 => capacity / 100,
            _ => self.target * RAMP / 100,
        };
        let higher = (self.target + step)
            .min(self.limit())
            .min(sending * HEADROOM / 100);
        (higher > self.target).then(|| {
            self.target = higher;
            Reason::Ramp
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAP: u64 = 9_000_000;
    const PACKET: u64 = 1200;

    fn ms(milliseconds: u64) -> Duration {
        Duration::from_millis(milliseconds)
    }

    struct Uplink {
        controller: Controller,
        at: Instant,
        owed: u64,
        highest: u32,
        lost: u32,
    }

    impl Uplink {
        fn new(cap: u64) -> Self {
            Self {
                controller: Controller::new(cap),
                at: Instant::now(),
                owed: 0,
                highest: 0,
                lost: 0,
            }
        }

        fn target(&self) -> u64 {
            self.controller.target()
        }

        fn send(&mut self, time: Duration, bits: u64, carried: u64) {
            for _ in 0..time.as_millis() / 10 {
                self.at += ms(10);
                self.owed += bits / 800;
                while self.owed >= PACKET {
                    self.owed -= PACKET;
                    self.controller.sent(self.at, PACKET as usize);
                }
            }
            let arrived = carried * time.as_millis() as u64 / 1000 / 8 / PACKET;
            self.highest = self.highest.wrapping_add(arrived as u32);
        }

        fn report(&mut self, trip: Option<Duration>, lost: u8) -> Option<Reason> {
            let reception = Reception {
                fraction_lost: lost,
                highest: self.highest,
                lost: self.lost,
                ..Reception::default()
            };
            self.controller.report(self.at, trip, &reception)
        }

        fn seconds(
            &mut self,
            count: usize,
            bits: u64,
            trip: Option<Duration>,
            lost: u8,
        ) -> Vec<Option<Reason>> {
            (0..count)
                .map(|_| {
                    self.send(Duration::from_secs(1), bits, bits);
                    self.report(trip, lost)
                })
                .collect()
        }

        fn busy(&mut self, count: usize, trip: Option<Duration>, lost: u8) -> Vec<Option<Reason>> {
            (0..count)
                .map(|_| {
                    let target = self.target();
                    self.seconds(1, target, trip, lost)[0]
                })
                .collect()
        }
    }

    fn near(rate: u64, wanted: u64) -> bool {
        rate.abs_diff(wanted) <= wanted / 100
    }

    #[test]
    fn starts_below_the_cap() {
        assert_eq!(Controller::new(CAP).target(), 2_500_000);
        assert_eq!(Controller::new(3_500_000).target(), 2_500_000);
        assert_eq!(
            Controller::new(1_000_000).target(),
            1_000_000,
            "never past it"
        );
        assert_eq!(Controller::new(100_000).target(), FLOOR);
    }

    #[test]
    fn ramps_up_to_the_cap_while_the_round_trip_stays_short() {
        let mut uplink = Uplink::new(CAP);
        let said = uplink.busy(3, Some(ms(40)), 0);
        assert!(
            said.iter().all(|&said| said == Some(Reason::Ramp)),
            "{said:?}"
        );
        assert_eq!(
            uplink.target(),
            2_500_000 * 108 / 100 * 108 / 100 * 108 / 100
        );
        uplink.busy(30, Some(ms(50)), 0);
        assert_eq!(uplink.target(), CAP, "within NEAR of the lowest");
        assert_eq!(uplink.controller.baseline(), Some(ms(40)));
    }

    #[test]
    fn does_not_ramp_without_a_round_trip() {
        let mut uplink = Uplink::new(CAP);
        let said = uplink.busy(10, None, 0);
        assert!(said.iter().all(Option::is_none));
        assert_eq!(uplink.target(), 2_500_000);
    }

    #[test]
    fn backs_off_when_the_round_trip_stays_up() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(20, Some(ms(50)), 0);
        let before = uplink.target();
        assert_eq!(uplink.busy(2, Some(ms(90)), 0), [None, None]);
        assert_eq!(uplink.target(), before);
        assert_eq!(
            uplink.busy(2, Some(ms(300)), 0),
            [None, Some(Reason::Queuing)]
        );
        assert!(
            near(uplink.target(), before * 85 / 100),
            "{}",
            uplink.target()
        );
        assert_eq!(uplink.busy(2, Some(ms(50)), 0), [None, None]);
        assert_eq!(uplink.busy(1, Some(ms(50)), 0), [Some(Reason::Ramp)]);
    }

    #[test]
    fn a_lone_slow_report_does_not_back_off() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(2, Some(ms(50)), 0);
        let said = [
            uplink.busy(1, Some(ms(300)), 0),
            uplink.busy(1, Some(ms(50)), 0),
            uplink.busy(1, Some(ms(300)), 0),
        ];
        assert!(!said.concat().contains(&Some(Reason::Queuing)), "{said:?}");
    }

    #[test]
    fn backs_off_on_loss_and_holds_on_a_little() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(5, Some(ms(50)), 0);
        let before = uplink.target();
        assert_eq!(uplink.busy(1, Some(ms(50)), 10), [None], "4%: holds");
        assert_eq!(uplink.target(), before);
        assert_eq!(uplink.busy(1, Some(ms(50)), 40), [Some(Reason::Loss)]);
        assert!(
            near(uplink.target(), before * 85 / 100),
            "{}",
            uplink.target()
        );
        assert_eq!(
            uplink.busy(1, None, 40),
            [Some(Reason::Loss)],
            "without a round trip too"
        );
    }

    #[test]
    fn never_goes_below_the_floor() {
        let mut uplink = Uplink::new(CAP);
        let said = uplink.busy(40, None, 255);
        assert_eq!(uplink.target(), FLOOR);
        assert_eq!(said.last(), Some(&None), "nothing left to drop");
    }

    #[test]
    fn follows_the_cap_and_discords_estimate() {
        let mut uplink = Uplink::new(CAP);
        assert_eq!(uplink.controller.set_estimate(2_000_000), Some(Reason::Cap));
        assert_eq!(uplink.target(), 2_000_000);
        uplink.busy(10, Some(ms(50)), 0);
        assert_eq!(uplink.target(), 2_000_000, "never past the estimate");
        assert_eq!(uplink.controller.set_estimate(100_000), Some(Reason::Cap));
        assert_eq!(uplink.target(), FLOOR, "nor below the floor");
        assert_eq!(uplink.controller.set_estimate(20_000_000), None);
        uplink.busy(40, Some(ms(50)), 0);
        assert_eq!(
            uplink.target(),
            CAP,
            "an estimate past the cap leaves the cap"
        );
        assert_eq!(uplink.controller.set_cap(3_500_000), Some(Reason::Cap));
        assert_eq!(uplink.target(), 3_500_000);
    }

    #[test]
    fn does_not_rise_far_past_what_is_sent() {
        let mut uplink = Uplink::new(CAP);
        uplink.seconds(30, 500_000, Some(ms(40)), 0);
        let sending = uplink.controller.sending(uplink.at).unwrap();
        assert!(near(sending, 500_000), "{sending}");
        assert_eq!(uplink.target(), 2_500_000, "never lowered by it either");
        uplink.busy(3, Some(ms(40)), 0);
        assert_eq!(
            uplink.target(),
            2_500_000 * 108 / 100 * 108 / 100 * 108 / 100
        );
    }

    #[test]
    fn does_not_rise_without_knowing_what_was_sent() {
        let mut uplink = Uplink::new(CAP);
        assert_eq!(uplink.report(Some(ms(40)), 0), None);
        assert_eq!(uplink.target(), 2_500_000);
    }

    #[test]
    fn follows_what_is_sent_within_half_a_second() {
        let mut uplink = Uplink::new(CAP);
        uplink.send(Duration::from_secs(3), 1_000_000, 1_000_000);
        uplink.send(ms(500), 6_000_000, 6_000_000);
        let sending = uplink.controller.sending(uplink.at).unwrap();
        assert!(near(sending, 6_000_000), "{sending}");
        uplink.send(ms(500), 0, 0);
        assert_eq!(uplink.controller.sending(uplink.at), Some(0));
    }

    #[test]
    fn backs_off_below_what_was_received() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(20, Some(ms(40)), 0);
        assert_eq!(uplink.target(), CAP);
        uplink.seconds(1, 4_000_000, None, 40);
        assert!(
            near(uplink.target(), 4_000_000 * 85 / 100),
            "{}",
            uplink.target()
        );
    }

    #[test]
    fn backs_off_to_what_the_uplink_carried_after_a_jump() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(20, Some(ms(40)), 0);
        assert_eq!(uplink.target(), CAP);
        uplink.seconds(20, 1_000_000, Some(ms(40)), 0);
        assert_eq!(uplink.target(), CAP, "a calm picture leaves the target");
        let mut said = vec![];
        for trip in [200, 400] {
            uplink.send(ms(500), CAP, 5_000_000);
            said.push(uplink.report(Some(ms(trip)), 0));
        }
        assert_eq!(said, [None, Some(Reason::Queuing)]);
        let target = uplink.target();
        assert!(near(target, 5_000_000 * 85 / 100), "{target}");
        uplink.busy(3, Some(ms(40)), 0);
        let after = uplink.target();
        uplink.busy(1, Some(ms(40)), 0);
        let step = uplink.target() - after;
        assert!(near(step, 50_000), "{step}");
    }

    #[test]
    fn rises_slowly_near_the_rate_it_backed_off_from() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(5, Some(ms(40)), 0);
        let capacity = uplink.target();
        uplink.busy(1, None, 40);
        assert!(near(uplink.target(), capacity * 85 / 100));
        uplink.busy(3, Some(ms(40)), 0);
        let after = uplink.target();
        uplink.busy(1, Some(ms(40)), 0);
        let step = uplink.target() - after;
        assert!(near(step, capacity / 100), "{step} of {capacity}");
        let mut reached = None;
        for _ in 0..60 {
            let before = uplink.target();
            uplink.busy(1, Some(ms(40)), 0);
            if uplink.target() - before > capacity * 2 / 100 {
                reached = Some(before);
                break;
            }
        }
        let reached = reached.expect("rose faster again");
        assert!(reached > capacity * 115 / 100, "{reached} of {capacity}");
    }

    #[test]
    fn ignores_a_received_count_that_does_not_add_up() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(2, Some(ms(40)), 0);
        uplink.highest = uplink.highest.wrapping_add(1 << 30);
        uplink.busy(1, Some(ms(40)), 0);
        assert_eq!(uplink.controller.received(), None);
    }

    #[test]
    fn forgets_round_trips_from_long_ago() {
        let mut uplink = Uplink::new(CAP);
        uplink.busy(1, Some(ms(20)), 0);
        uplink.busy(61, Some(ms(150)), 0);
        assert_eq!(
            uplink.controller.baseline(),
            Some(ms(150)),
            "the path changed"
        );
    }
}
