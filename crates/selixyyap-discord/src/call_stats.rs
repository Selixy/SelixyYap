use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
    time::Duration,
};

use crate::voice_connection::lock;

pub const PING_EVERY: Duration = Duration::from_secs(5);
pub const PINGS: usize = 60;

#[derive(Debug, Default)]
pub struct CallStats(Mutex<Stats>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub pings: VecDeque<u16>,
    pub loss: Option<f32>,
    pub end_to_end: bool,
    pub privacy_code: Option<String>,
}

impl CallStats {
    pub fn read(&self) -> Stats {
        lock(&self.0).clone()
    }

    pub fn summary(&self) -> (Option<u16>, Option<f32>, bool) {
        let stats = lock(&self.0);
        (stats.pings.back().copied(), stats.loss, stats.end_to_end)
    }

    pub(crate) fn ping(&self, round_trip: Duration) {
        let mut stats = lock(&self.0);
        if stats.pings.capacity() < PINGS {
            stats.pings.reserve_exact(PINGS);
        }
        if stats.pings.len() == PINGS {
            stats.pings.pop_front();
        }
        stats
            .pings
            .push_back(round_trip.as_millis().min(u128::from(u16::MAX)) as u16);
    }

    pub(crate) fn encryption(&self, end_to_end: bool, code: Option<&str>) {
        let mut stats = lock(&self.0);
        stats.end_to_end = end_to_end;
        let code = code.filter(|_| end_to_end);
        if stats.privacy_code.as_deref() != code {
            stats.privacy_code = code.map(str::to_owned);
        }
    }

    fn loss(&self, loss: f32) {
        lock(&self.0).loss = Some(loss);
    }
}

#[derive(Default)]
pub(crate) struct Reported(HashMap<u32, (u32, u32)>);

impl Reported {
    pub fn learn(&mut self, stats: &CallStats, rtcp: &[u8], ours: &[u32]) {
        let (mut lost, mut expected) = (0i64, 0i64);
        let mut compared = false;
        for (ssrc, lost_now, highest) in crate::rtp::report_blocks(rtcp) {
            if !ours.contains(&ssrc) {
                continue;
            }
            if let Some((lost_before, highest_before)) = self.0.insert(ssrc, (lost_now, highest)) {
                compared = true;
                lost += i64::from(lost_now) - i64::from(lost_before);
                expected += i64::from(highest.wrapping_sub(highest_before));
            }
        }
        if compared {
            let share = if expected == 0 {
                0.0
            } else {
                (lost as f32 / expected as f32).clamp(0.0, 1.0) * 100.0
            };
            stats.loss(share);
        }
    }

    pub fn reset(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rtp::receiver_report;

    #[test]
    fn keeps_the_last_pings() {
        let stats = CallStats::default();
        for ping in 0..PINGS as u64 + 5 {
            stats.ping(Duration::from_millis(ping));
        }
        let read = stats.read();
        assert_eq!(read.pings.len(), PINGS);
        assert_eq!(read.pings.front(), Some(&5));
        assert_eq!(stats.summary().0, Some(PINGS as u16 + 4));
    }

    #[test]
    fn loss_is_the_share_lost_between_reports() {
        let (stats, mut reported) = (CallStats::default(), Reported::default());
        let report = |lost, highest| receiver_report(1, 7, (highest, lost, 0), (0, 0));
        reported.learn(&stats, &report(2, 100), &[7]);
        assert_eq!(stats.read().loss, None, "nothing to compare yet");
        reported.learn(&stats, &report(7, 200), &[7]);
        assert_eq!(stats.read().loss, Some(5.0));
        reported.learn(&stats, &receiver_report(1, 8, (900, 900, 0), (0, 0)), &[7]);
        assert_eq!(stats.read().loss, Some(5.0));
        reported.learn(&stats, &report(7, 200), &[7]);
        assert_eq!(stats.read().loss, Some(0.0), "nothing sent since");
    }

    #[test]
    fn keeps_the_privacy_code_only_while_end_to_end() {
        let stats = CallStats::default();
        stats.encryption(true, Some("123"));
        assert_eq!(stats.read().privacy_code.as_deref(), Some("123"));
        stats.encryption(false, Some("123"));
        assert_eq!(stats.read().privacy_code, None);
    }
}
