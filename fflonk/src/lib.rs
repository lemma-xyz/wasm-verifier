#![feature(allocator_api)]
mod constraint_system;
mod copy_constraints;
mod opening;
mod polynomial;
mod preprocessing;
mod trace_constraints;
mod transcript;
mod verifier;

use bellman::bn256::*;
use bellman::{CurveAffine, CurveProjective, Engine, Field, PrimeField};
use constraint_system::*;
use std::alloc::Allocator;

use constraint_system::*;
use copy_constraints::*;
use opening::*;
use polynomial::*;
use preprocessing::*;
use trace_constraints::*;
use transcript::*;
pub use verifier::*;

pub struct VerificationKey {
    c0: G1Affine,
    domain_size: usize,
    g2_elements: [G2Affine; 2],
}

impl VerificationKey {
    pub fn dummy() -> VerificationKey {
        VerificationKey {
            c0: G1Affine::zero(),
            domain_size: 0,
            g2_elements: [G2Affine::zero(); 2],
        }
    }
}

pub struct Proof {
    // no public inputs
    c1: G1Affine,
    c2: G1Affine,
    aggregation: G1Affine,
    linearization: G1Affine,
    evaluations: [Fr; 6 + 4 + 3],
    lagrange_basis_inverses: Vec<Fr>,
}

impl Proof {
    pub fn dummy() -> Proof {
        Proof {
            c1: G1Affine::zero(),
            c2: G1Affine::zero(),
            aggregation: G1Affine::zero(),
            linearization: G1Affine::zero(),
            evaluations: [Fr::zero(); 6 + 4 + 3],
            lagrange_basis_inverses: Vec::new(),
        }
    }
}

pub fn prove_with_preprocessing<A, T>(
    prover_witnesses: ProverWitnesses<A>,
    preprocessing: Preprocessing<A>,
    vk: VerificationKey,
) -> Proof
where
    A: Allocator + Default + Clone,
    T: Transcript<Bn256>,
{
    let domain_size = vk.domain_size;

    let mut transcript = KeccakTranscript::new();
    transcript.record_commitment(&vk.c0);

    let trace_constraint_degree = 3;
    let trace_constraint_lde_degree = (trace_constraint_degree - 1) * domain_size;
    let copy_permutation_constraint_degree = 4;
    let copy_permutation_constraint_lde_degree =
        (copy_permutation_constraint_degree - 1) * domain_size;

    let system_lde_degree = trace_constraint_degree.max(copy_permutation_constraint_lde_degree);
    assert_eq!(system_lde_degree, 3 * domain_size);

    let mut trace_monomials: [Vec<Fr>; 3] =
        std::array::from_fn(|_| Vec::with_capacity(domain_size));

    let mut trace_ldes: [Vec<Fr>; 3] =
        std::array::from_fn(|_| Vec::with_capacity(system_lde_degree));

    for ((witness_column, witness_monomial), witness_lde) in prover_witnesses
        .0
        .iter()
        .zip(trace_monomials.iter_mut())
        .zip(trace_ldes.iter_mut())
    {
        unsafe {
            witness_monomial.set_len(domain_size);
        }
        interpolate_into(&witness_column, witness_monomial);
        low_degree_extensions_into(
            witness_monomial,
            witness_lde,
            domain_size,
            system_lde_degree,
        );
    }

    let mut preprocessing_monomials: [Vec<Fr>; 6] =
        std::array::from_fn(|_| Vec::with_capacity(domain_size));

    let mut preprocessing_ldes: [Vec<Fr>; 6] =
        std::array::from_fn(|_| Vec::with_capacity(system_lde_degree));

    for ((preprocessing_column, preprocessing_monomial), witness_lde) in preprocessing
        .0
        .iter()
        .zip(preprocessing_monomials.iter_mut())
        .zip(preprocessing_ldes.iter_mut())
    {
        unsafe {
            preprocessing_monomial.set_len(domain_size);
        }
        interpolate_into(&preprocessing_column, preprocessing_monomial);
        low_degree_extensions_into(
            preprocessing_monomial,
            witness_lde,
            domain_size,
            trace_constraint_lde_degree,
        );
    }
    let vanishing_inverse_lde = vanishing_inverse_lde(domain_size, system_lde_degree);

    let arithmetic_constraint_monomial = prove_arithmetic_constraitns_over_lde(
        &trace_ldes,
        &preprocessing_ldes,
        &vanishing_inverse_lde,
        domain_size,
    );

    let c1_monomial = intersperse_first_round_monomials(
        &trace_monomials,
        &arithmetic_constraint_monomial,
        domain_size,
    );
    let c1 = commit_monomial(&c1_monomial);

    transcript.record_commitment(&c1);

    // second round
    // alpha and beta for the grand product
    let beta = transcript.draw_challenge();
    let gamma = transcript.draw_challenge();
    let non_residues = compute_non_residues_for_copy_permutation();

    let grand_product_monomial = comput_grand_product(
        &prover_witnesses,
        &preprocessing,
        beta,
        gamma,
        non_residues,
        domain_size,
    );

    let (first_grand_product_constraint_monomial, second_grand_product_constraint_monomial) =
        prove_copy_permutation_constraints_over_lde(
            &trace_ldes,
            &preprocessing_ldes,
            &vanishing_inverse_lde,
            beta,
            gamma,
            non_residues,
            domain_size,
            system_lde_degree,
        );

    let c2_monomial = intersperse_second_round_monomials(
        &grand_product_monomial,
        &first_grand_product_constraint_monomial,
        &second_grand_product_constraint_monomial,
        domain_size,
    );

    let c2 = commit_monomial(&c2_monomial);

    transcript.record_commitment(&c2);

    let z = transcript.draw_challenge();

    // LCM(6, 4, 3) = 24
    let z24 = z.pow(&[24u64]);

    let z4 = z.pow(&[4u64]);
    assert_eq!(z4.pow(&[6u64]), z24);
    let z6 = z.pow(&[6u64]);
    assert_eq!(z6.pow(&[4u64]), z24);
    let z8 = z.pow(&[8u64]);
    assert_eq!(z8.pow(&[3u64]), z24);

    let preprocessing_evaluations: [Fr; 6] = preprocessing_monomials
        .iter()
        .map(|m| evaluate_monomial_at(m, z4))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let trace_evaluations: [Fr; 4] = trace_monomials
        .iter()
        .chain(&[arithmetic_constraint_monomial])
        .map(|m| evaluate_monomial_at(m, z6))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let copy_permutation_evaluations: [Fr; 3] = [
        &grand_product_monomial,
        &first_grand_product_constraint_monomial,
        &second_grand_product_constraint_monomial,
    ]
    .iter()
    .map(|m| evaluate_monomial_at(m, z8))
    .collect::<Vec<_>>()
    .try_into()
    .unwrap();
    let mut all_evaluations = [Fr::zero(); 6 + 4 + 3];
    all_evaluations[..6].copy_from_slice(&preprocessing_evaluations);
    all_evaluations[6..6 + 4].copy_from_slice(&trace_evaluations);
    all_evaluations[6 + 4..6 + 4 + 3].copy_from_slice(&copy_permutation_evaluations);

    for evaluation in all_evaluations.iter().cloned() {
        transcript.record_evaluation(evaluation);
    }

    let aggregation_challenge = transcript.draw_challenge();

    let c0_monomial = intersperse_preprocessing_monomials(&preprocessing_monomials, domain_size);
    let (interpolat0, interpolat1, interpolat2) = compute_interpolants(
        preprocessing_evaluations,
        trace_evaluations,
        copy_permutation_evaluations,
    );
    let aggregated_monomial = aggregate_openings(
        &c0_monomial,
        &c1_monomial,
        &c2_monomial,
        interpolat0,
        interpolat1,
        interpolat2,
        aggregation_challenge,
    );
    let aggregated_commitment = commit_monomial(&aggregated_monomial);

    transcript.record_commitment(&aggregated_commitment);

    let linearization_challenge = transcript.draw_challenge();

    let linearized_monomial = linearize_openings(
        aggregated_monomial,
        c0_monomial,
        c1_monomial,
        c2_monomial,
        interpolat0,
        interpolat1,
        interpolat2,
        aggregation_challenge,
        linearization_challenge,
    );

    let linearization_commitment = commit_monomial(&linearized_monomial);

    Proof {
        c1,
        c2,
        aggregation: aggregated_commitment,
        linearization: linearization_commitment,
        evaluations: all_evaluations,
        lagrange_basis_inverses: Vec::new(),
    }
}
