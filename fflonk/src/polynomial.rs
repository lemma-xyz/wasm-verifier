use super::*;

pub fn low_degree_extensions_into(
    coefficients: &[Fr],
    lde: &mut [Fr],
    domain_size: usize,
    degree: usize,
) -> Vec<Fr> {
    todo!()
}

pub fn vanishing_inverse_over_coset(domain_size: usize) -> Vec<Fr> {
    todo!()
}
pub fn vanishing_inverse_lde(domain_size: usize, lde_degree: usize) -> Vec<Fr> {
    todo!()
}

pub fn compute_powers_of_domain_element(domain_size: usize) -> Vec<Fr> {
    todo!()
}

pub fn compute_powers_of_domain_element_lde(domain_size: usize, lde_degree: usize) -> Vec<Fr> {
    todo!()
}

pub fn evaluate_monomial_over_coset_into(
    coset_idx: usize,
    coefficients: &[Fr],
    coset_evaluations: &mut [Fr],
) -> Vec<Fr> {
    todo!()
}

pub fn evaluate_monomial_into(coefficients: &[Fr], evaluations: &mut [Fr]) -> Vec<Fr> {
    todo!()
}

pub fn evaluate_monomial_at(monomial: &[Fr], point: Fr) -> Fr {
    todo!()
}

pub fn interpolate_into(evaluations: &[Fr], coefficients: &mut [Fr]) -> Vec<Fr> {
    todo!()
}

pub fn add_assign(this: &mut [Fr], other: &[Fr]) {
    todo!()
}

pub fn sub_assign(this: &mut [Fr], other: &[Fr]) {
    todo!()
}

pub fn mul_assign(this: &mut [Fr], other: &[Fr]) {
    todo!()
}

pub fn scale(this: &mut [Fr], scalar: Fr) {
    todo!()
}

pub fn add_constant(this: &mut [Fr], scalar: Fr) {
    todo!()
}

pub fn batch_inverse(this: &mut [Fr]) {
    todo!()
}

pub fn horner_evaluation(coeffs: &[Fr], x: Fr) -> Fr {
    todo!()
}

pub fn intersperse_preprocessing_monomials<A>(
    preprocessing_monomials: &[Vec<Fr, A>; 6],
    domain_size: usize,
) -> Vec<Fr, A>
where
    A: Allocator,
{
    todo!()
}
pub fn intersperse_first_round_monomials<A>(
    trace_monomials: &[Vec<Fr, A>; 3],
    arithmetic_constraint_monomial: &[Fr],
    domain_size: usize,
) -> Vec<Fr, A>
where
    A: Allocator,
{
    todo!()
}

pub fn intersperse_second_round_monomials(
    grand_product_monomial: &[Fr],
    grand_product_first_constraint: &[Fr],
    grand_product_second_constraint: &[Fr],
    domain_size: usize,
) -> Vec<Fr> {
    todo!()
}

pub fn commit_monomial(monomial: &[Fr]) -> G1Affine {
    todo!()
}
