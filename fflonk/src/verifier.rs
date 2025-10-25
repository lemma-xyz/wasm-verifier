use super::*;

pub fn verify(proof: Proof, vk: VerificationKey) -> bool {
    // replay transcript and get challenges,
    // compute evaluations of the interpolants
    // aggregation
    // linearization
    // pairing
    let domain_size = vk.domain_size;
    let mut transcript = KeccakTranscript::new();
    transcript.record_commitment(&vk.c0);
    transcript.record_commitment(&proof.c1);

    let beta = transcript.draw_challenge();
    let gamma = transcript.draw_challenge();
    let non_residues = compute_non_residues_for_copy_permutation();

    transcript.record_commitment(&proof.c2);
    let z = transcript.draw_challenge();

    // LCM(6, 4, 3) = 24
    let z24 = z.pow(&[24u64]);

    let z4 = z.pow(&[4u64]);
    assert_eq!(z4.pow(&[6u64]), z24);
    let z6 = z.pow(&[6u64]);
    assert_eq!(z6.pow(&[4u64]), z24);
    let z8 = z.pow(&[8u64]);
    assert_eq!(z8.pow(&[3u64]), z24);
    for evaluation in proof.evaluations.iter().cloned() {
        transcript.record_evaluation(evaluation);
    }
    let aggregation_challenge = transcript.draw_challenge();

    transcript.record_commitment(&proof.aggregation);
    let linearization_challenge = transcript.draw_challenge();
    let (interpolant0, interpolant1, interpolant2) = compute_interpolants(
        proof.evaluations[..6].try_into().unwrap(),
        proof.evaluations[6..6 + 4].try_into().unwrap(),
        proof.evaluations[6 + 4..].try_into().unwrap(),
    );

    let interpolant_evals = evaluate_interpolants_at_point(
        interpolant0,
        interpolant1,
        interpolant2,
        linearization_challenge,
    );
    let [v0, v1, v2] = evaluate_vanishing_sets_at_point(linearization_challenge);
    let v0_inv = v0.inverse().unwrap();
    let _v1_inv = v1.inverse().unwrap();
    let _v2_inv = v2.inverse().unwrap();

    let mut first_factor = v0_inv.clone();
    first_factor.mul_assign(&v1);
    first_factor.mul_assign(&aggregation_challenge);

    let mut second_factor = v0_inv.clone();
    second_factor.mul_assign(&v2);
    second_factor.mul_assign(&aggregation_challenge);
    second_factor.mul_assign(&aggregation_challenge);

    let mut aggregated_commitment = vk.c0.into_projective();
    let first_part = proof.c1.mul(first_factor.into_repr());
    aggregated_commitment.add_assign(&first_part);
    let second_part = proof.c2.mul(second_factor.into_repr());
    aggregated_commitment.add_assign(&second_part);

    let mut aggregated_interpolant_at_point = interpolant_evals[0];

    let mut first_part = interpolant_evals[1];
    first_part.mul_assign(&first_factor);
    aggregated_interpolant_at_point.add_assign(&first_part);

    let mut second_part = interpolant_evals[2];
    second_part.mul_assign(&first_factor);
    aggregated_interpolant_at_point.add_assign(&second_part);

    // e([C(x)]−[r(y)·G1]−[ZT(y)/ZT\S0(y)·W]+[y·W′],G2)·e(−W′,x·G2)=1
    let one = G1Affine::one();
    let t0 = one.mul(aggregated_interpolant_at_point.into_repr());

    let mut v1v2 = v1;
    v1v2.mul_assign(&v2);
    let t1 = proof.aggregation.mul(v1v2.into_raw_repr());

    let t2 = proof.linearization.mul(linearization_challenge.into_repr());

    let mut lhs = aggregated_commitment;
    lhs.sub_assign(&t0);
    lhs.sub_assign(&t1);
    lhs.add_assign(&t2);

    let mut rhs = proof.linearization;
    rhs.negate();

    let valid = Bn256::final_exponentiation(&Bn256::miller_loop(&[
        (&lhs.into_affine().prepare(), &vk.g2_elements[0].prepare()),
        (&rhs.prepare(), &vk.g2_elements[1].prepare()),
    ]))
    .unwrap()
        == <Bn256 as Engine>::Fqk::one();
    assert!(valid, "invalid pairing");

    true
}
