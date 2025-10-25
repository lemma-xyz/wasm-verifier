use super::*;

pub fn prove_arithmetic_constraitns_over_lde<A>(
    trace_witness_ldes: &[Vec<Fr, A>; 3],
    preprocessing_ldes: &[Vec<Fr, A>],
    vanishing_inverse_lde: &[Fr],
    domain_size: usize,
) -> Vec<Fr, A>
where
    A: Allocator + Default + Clone,
{
    let constraint_degree = 3;
    let lde_degree = (constraint_degree - 1) * domain_size;

    let mut iter = trace_witness_ldes.iter();
    let (lde_a, _) = iter.next().unwrap().split_at(lde_degree);
    let (lde_b, _) = iter.next().unwrap().split_at(lde_degree);
    let (lde_c, _) = iter.next().unwrap().split_at(lde_degree);
    assert!(iter.next().is_none());

    let mut iter = preprocessing_ldes.iter();
    let (lde_selector_add, _) = iter.next().unwrap().split_at(lde_degree);
    let (lde_selector_mul, _) = iter.next().unwrap().split_at(lde_degree);
    let (lde_constant, _) = iter.next().unwrap().split_at(lde_degree);
    assert!(iter.next().is_none());

    let (lde_vanishing_inverse, _) = vanishing_inverse_lde.split_at(lde_degree);

    // qA*(a + b) + qMul*a*b - c + constant == 0 mod Zh
    let mut lde_result = lde_a[..lde_degree].to_vec();
    add_assign(&mut lde_result, lde_b);
    mul_assign(&mut lde_result, lde_selector_add);

    let mut second_term = lde_a.to_vec();
    mul_assign(&mut second_term, lde_b);
    mul_assign(&mut second_term, lde_selector_mul);

    add_assign(&mut lde_result, &second_term);
    sub_assign(&mut lde_result, lde_c);
    add_assign(&mut lde_result, lde_constant);

    mul_assign(&mut lde_result, lde_vanishing_inverse);

    let mut monomial_result = Vec::with_capacity_in(domain_size, A::default());

    interpolate_into(&lde_result, &mut monomial_result);

    monomial_result
}
