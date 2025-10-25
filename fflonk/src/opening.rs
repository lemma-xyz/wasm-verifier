use super::*;

pub fn aggregate_openings<A>(
    c0_monomial: &Vec<Fr, A>,
    c1_monomial: &Vec<Fr, A>,
    c2_monomial: &Vec<Fr, A>,
    interpolat0: [Fr; 6],
    interpolat1: [Fr; 4],
    interpolat2: [Fr; 3],
    aggregation_challenge: Fr,
) -> Vec<Fr>
where
    A: Allocator,
{
    todo!()
}

pub fn linearize_openings<A>(
    aggregated_monomial: Vec<Fr, A>,
    c0_monomial: Vec<Fr, A>,
    c1_monomial: Vec<Fr, A>,
    c2_monomial: Vec<Fr, A>,
    interpolat0: [Fr; 6],
    interpolat1: [Fr; 4],
    interpolat2: [Fr; 3],
    aggregation_challenge: Fr,
    linearization_challenge: Fr,
) -> Vec<Fr>
where
    A: Allocator,
{
    todo!()
}

pub fn compute_interpolants(
    preprocessing_evaluations: [Fr; 6],
    trace_evaluations: [Fr; 4],
    copy_permutation_evaluations: [Fr; 3],
) -> ([Fr; 6], [Fr; 4], [Fr; 3]) {
    todo!()
}

pub fn evaluate_interpolants_at_point(
    first_round_interpolant: [Fr; 6],
    second_round_interpolant: [Fr; 4],
    third_round_interpolant: [Fr; 3],
    point: Fr,
) -> [Fr; 3] {
    todo!()
}

pub fn compute_vanishings_for_opening_sets() -> [Vec<Fr>; 3] {
    todo!()
}

pub fn evaluate_vanishing_sets_at_point(point: Fr) -> [Fr; 3] {
    todo!()
}
