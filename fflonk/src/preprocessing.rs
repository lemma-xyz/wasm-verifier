use super::*;

pub fn compute_verification_key<A>(
    preprocessing: Preprocessing<A>,
    domain_size: usize,
) -> VerificationKey
where
    A: Allocator,
{
    VerificationKey {
        c0: compute_preprocessing_commitment(preprocessing, domain_size),
        domain_size,
        g2_elements: [G2Affine::zero(), G2Affine::one()], // TODO
    }
}

pub fn compute_preprocessing_commitment<A>(
    preprocessing: Preprocessing<A>,
    domain_size: usize,
) -> G1Affine
where
    A: Allocator,
{
    let mut preprocessing_monomials: [Vec<Fr>; 6] =
        std::array::from_fn(|_| Vec::with_capacity(domain_size));

    for (preprocessing_column, preprocessing_monomial) in preprocessing
        .0
        .iter()
        .zip(preprocessing_monomials.iter_mut())
    {
        unsafe {
            preprocessing_monomial.set_len(domain_size);
        }
        interpolate_into(&preprocessing_column, preprocessing_monomial);
    }

    let preprocessing_monomial =
        intersperse_preprocessing_monomials(&preprocessing_monomials, domain_size);

    commit_monomial(&preprocessing_monomial)
}
