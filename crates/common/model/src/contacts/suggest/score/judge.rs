use super::{
    proofs::{Proof, Traits, compare},
    weights::{MAX_SCORE, PROBABLE_FROM, UNCERTAIN_FROM},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    Uncertain,
    Probable,
    Certain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub confidence: Confidence,
    pub points: u32,
    pub proofs: Vec<Proof>,
}

fn level(points: u32, proofs: &[Proof]) -> Option<Confidence> {
    if proofs.contains(&Proof::Phone) {
        return Some(Confidence::Certain);
    }
    match points {
        points if points >= PROBABLE_FROM => Some(Confidence::Probable),
        points if points >= UNCERTAIN_FROM => Some(Confidence::Uncertain),
        _ => None,
    }
}

pub fn judge(card: &[Traits], lone: &Traits) -> Option<Score> {
    let mut proofs: Vec<Proof> = Vec::new();
    for known in card {
        for proof in compare(known, lone) {
            if !proofs.contains(&proof) {
                proofs.push(proof);
            }
        }
    }
    if proofs.contains(&Proof::Name) {
        proofs.retain(|proof| *proof != Proof::FirstName);
    }
    proofs.sort_by_key(|proof| std::cmp::Reverse(proof.weight()));
    let points = proofs
        .iter()
        .map(|proof| proof.weight())
        .sum::<u32>()
        .min(MAX_SCORE);
    Some(Score {
        confidence: level(points, &proofs)?,
        points,
        proofs,
    })
}
