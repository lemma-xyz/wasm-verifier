use super::*;

pub trait Transcript<E: Engine> {
    fn record_evaluation(&mut self, value: E::Fr);
    fn record_commitment(&mut self, value: &E::G1Affine);
    fn draw_challenge(&mut self) -> Fr;
}

pub struct KeccakTranscript;

impl Transcript<Bn256> for KeccakTranscript {
    fn record_evaluation(&mut self, value: Fr) {
        todo!()
    }

    fn record_commitment(&mut self, commitment: &G1Affine) {
        let (x, y) = commitment.as_xy();
        todo!()
    }

    fn draw_challenge(&mut self) -> Fr {
        todo!()
    }
}

impl KeccakTranscript {
    pub fn new() -> Self {
        todo!()
    }
}
