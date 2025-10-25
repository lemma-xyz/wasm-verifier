use super::*;

pub fn compute_non_residues_for_copy_permutation() -> [Fr; 3] {
    todo!()
}

pub fn prove_copy_permutation_constraints_over_lde<A>(
    trace_witness_ldes: &[Vec<Fr>; 3],
    preprocessing_ldes: &[Vec<Fr>],
    vanishing_inverse_lde: &[Fr],
    beta: Fr,
    gamma: Fr,
    mut non_residues: [Fr; 3],
    domain_size: usize,
    lde_degree: usize,
) -> (Vec<Fr, A>, Vec<Fr, A>)
where
    A: Allocator + Default + Clone,
{
    let mut iter = trace_witness_ldes.iter();
    let lde_a = iter.next().unwrap();
    let lde_b = iter.next().unwrap();
    let lde_c = iter.next().unwrap();
    assert!(iter.next().is_none());

    let mut iter = preprocessing_ldes[3..].iter();
    let lde_sigma_a = iter.next().unwrap();
    let lde_sigma_b = iter.next().unwrap();
    let lde_sigma_c = iter.next().unwrap();
    assert!(iter.next().is_none());

    let powers_of_domain_element_lde =
        compute_powers_of_domain_element_lde(domain_size, lde_degree);

    for non_residue in non_residues.iter_mut() {
        non_residue.mul_assign(&beta);
    }

    // (a + beta*non_residue*X + gamma)(b + beta*non_residue*X + gamma)(c + beta*non_residue*X + gamma)
    // -------------------------------------------------------------------------------------------
    // (a + beta*sigma_a + gamma)(b + beta*sigma_b + gamma)(c + beta*sigma_c + gamma)
    let mut num = powers_of_domain_element_lde.clone();
    scale(&mut num, non_residues[0].clone());
    add_constant(&mut num, gamma.clone());
    add_assign(&mut num, &lde_a);

    let mut tmp = powers_of_domain_element_lde.clone();
    scale(&mut tmp, non_residues[1].clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &lde_b);
    add_assign(&mut num, &tmp);

    let mut tmp = powers_of_domain_element_lde.clone();
    scale(&mut tmp, non_residues[2].clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &lde_c);
    add_assign(&mut num, &tmp);

    let mut denum = lde_sigma_a.clone();
    scale(&mut denum, beta.clone());
    add_constant(&mut denum, gamma.clone());
    add_assign(&mut denum, &lde_a);

    let mut tmp = lde_sigma_b.clone();
    scale(&mut tmp, beta.clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &lde_b);
    add_assign(&mut denum, &tmp);

    let mut tmp = lde_sigma_c.clone();
    scale(&mut tmp, beta.clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &lde_c);
    add_assign(&mut denum, &tmp);

    batch_inverse(&mut denum);
    mul_assign(&mut num, &denum);

    mul_assign(&mut num, vanishing_inverse_lde);

    let mut monomial_result = Vec::with_capacity_in(domain_size, A::default());

    interpolate_into(&num, &mut monomial_result);

    todo!()
}

pub fn comput_grand_product<A>(
    prover_witnesses: &ProverWitnesses<A>,
    preprocessing: &Preprocessing<A>,
    beta: Fr,
    gamma: Fr,
    non_residues: [Fr; 3],
    domain_size: usize,
) -> Vec<Fr, A>
where
    A: Allocator + Default,
{
    let mut iter = prover_witnesses.0.iter();
    let witness_column_a = iter.next().unwrap();
    let witness_column_b = iter.next().unwrap();
    let witness_column_c = iter.next().unwrap();
    assert!(iter.next().is_none());

    let mut iter = preprocessing.0.iter().skip(3);
    let sigma_a = iter.next().unwrap();
    let sigma_b = iter.next().unwrap();
    let sigma_c = iter.next().unwrap();
    assert!(iter.next().is_none());

    // (a + beta*non_residue*X + gamma)(b + beta*non_residue*X + gamma)(c + beta*non_residue*X + gamma)
    // -------------------------------------------------------------------------------------------
    // (a + beta*sigma_a + gamma)(b + beta*sigma_b + gamma)(c + beta*sigma_c + gamma)
    let powers_of_domain_generator = compute_powers_of_domain_element(domain_size);
    let mut num = powers_of_domain_generator.clone();
    scale(&mut num, non_residues[0].clone());
    add_constant(&mut num, gamma.clone());
    add_assign(&mut num, &witness_column_a);

    let mut tmp = powers_of_domain_generator.clone();
    scale(&mut tmp, non_residues[1].clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &witness_column_b);
    add_assign(&mut num, &tmp);

    let mut tmp = powers_of_domain_generator.clone();
    scale(&mut tmp, non_residues[2].clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &witness_column_c);
    add_assign(&mut num, &tmp);

    let mut denum = sigma_a.to_vec();
    scale(&mut denum, beta.clone());
    add_constant(&mut denum, gamma.clone());
    add_assign(&mut denum, &witness_column_a);

    let mut tmp = sigma_b.to_vec();
    scale(&mut tmp, beta.clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &witness_column_b);
    add_assign(&mut denum, &tmp);

    let mut tmp = sigma_c.to_vec();
    scale(&mut tmp, beta.clone());
    add_constant(&mut tmp, gamma.clone());
    add_assign(&mut tmp, &witness_column_c);
    add_assign(&mut denum, &tmp);

    batch_inverse(&mut denum);
    mul_assign(&mut num, &denum);

    let vanishing_inv_overs_coset = vanishing_inverse_over_coset(domain_size);

    mul_assign(&mut num, &vanishing_inv_overs_coset);

    let mut monomial_result = Vec::with_capacity_in(domain_size, A::default());

    interpolate_into(&num, &mut monomial_result);

    monomial_result
}
