use super::*;

use std::{alloc::Allocator, collections::HashMap};

#[derive(Clone)]
pub struct SimpleConstraintSystem<A: Allocator> {
    witness_colum_a: Vec<Variable, A>,
    witness_colum_b: Vec<Variable, A>,
    witness_colum_c: Vec<Variable, A>,
    selector_addition: Vec<Fr, A>,
    selector_multiplication: Vec<Fr, A>,
    constant_values: Vec<Fr, A>,

    copy_constraint_references: HashMap<Variable, Vec<(usize, usize)>>,

    variable_storage: Vec<Fr, A>,
    witness_variable_storage: Vec<Fr, A>,
    public_input_storage: Vec<Fr, A>,

    num_rows: usize,
}

pub struct DeviceAllocator;

impl DeviceAllocator {
    fn allocate(domain_size: usize) -> Self {
        todo!()
    }
}

const NUM_VARIABLES: u32 = 1 << 21;
const NUM_WITNESS_VARIABLES: u32 = 1 << 11;
const PREPROCESSING_ONLY: bool = false;

#[derive(Clone, Copy, Debug)]
pub enum Variable {
    Visible(u32),
    NonVisible(u32),
    PublicInput(u32),
}

pub enum Op {
    Add,
    Mul,
}

pub struct ProverWitnesses<A: Allocator>(pub [Vec<Fr, A>; 3]); // a, b, c
pub struct Preprocessing<A: Allocator>(pub [Vec<Fr, A>; 6]); // qAdd, qMul, constant, sigma_a, sigma_b, sigma_c

impl<A> SimpleConstraintSystem<A>
where
    A: Allocator + Default,
{
    fn new(domain_size: usize) -> Self {
        assert!(domain_size.is_power_of_two());

        Self {
            witness_colum_a: Vec::with_capacity_in(domain_size, A::default()),
            witness_colum_b: Vec::with_capacity_in(domain_size, A::default()),
            witness_colum_c: Vec::with_capacity_in(domain_size, A::default()),
            selector_addition: Vec::with_capacity_in(domain_size, A::default()),
            selector_multiplication: Vec::with_capacity_in(domain_size, A::default()),
            constant_values: Vec::with_capacity_in(domain_size, A::default()),

            variable_storage: Vec::with_capacity_in(NUM_VARIABLES as usize, A::default()),
            witness_variable_storage: Vec::with_capacity_in(NUM_VARIABLES as usize, A::default()),
            public_input_storage: Vec::new_in(A::default()),
            copy_constraint_references: HashMap::new(),
            num_rows: 0,
        }
    }

    pub fn alloc(&mut self, value: Option<Fr>) -> Variable {
        let idx = self.variable_storage.len();
        if PREPROCESSING_ONLY == false {
            self.variable_storage
                .push(value.expect("missing value of the variable"))
        }
        Variable::Visible(idx as u32)
    }

    pub fn alloc_witness(&mut self, value: Option<Fr>) -> Variable {
        let idx = self.witness_variable_storage.len();
        if PREPROCESSING_ONLY == false {
            self.variable_storage
                .push(value.expect("missing value of the witness variable"))
        }
        Variable::NonVisible(idx as u32)
    }

    pub fn alloc_public_input(&mut self, value: Option<Fr>) -> Variable {
        let idx = self.public_input_storage.len();
        if PREPROCESSING_ONLY == false {
            self.variable_storage
                .push(value.expect("missing value of the public input variable"))
        }
        Variable::PublicInput(idx as u32)
    }

    pub fn add(&mut self, a: Variable, b: Variable) -> Variable {
        self.store_constraint(a, b, Op::Add)
    }

    pub fn mul(&mut self, a: Variable, b: Variable) -> Variable {
        self.store_constraint(a, b, Op::Mul)
    }

    fn store_constraint(&mut self, a: Variable, b: Variable, op: Op) -> Variable {
        let trace_length_at_row = self.num_rows;

        assert_eq!(
            trace_length_at_row,
            self.witness_colum_a.len(),
            "Inconsistent trace at row {trace_length_at_row}"
        );
        assert_eq!(
            trace_length_at_row,
            self.witness_colum_b.len(),
            "Inconsistent trace at row {trace_length_at_row}"
        );
        assert_eq!(
            trace_length_at_row,
            self.witness_colum_c.len(),
            "Inconsistent trace at row {trace_length_at_row}"
        );
        assert_eq!(
            trace_length_at_row,
            self.selector_addition.len(),
            "Inconsistent trace at row {trace_length_at_row}"
        );
        assert_eq!(
            trace_length_at_row,
            self.selector_multiplication.len(),
            "Inconsistent trace at row {trace_length_at_row}"
        );
        assert_eq!(
            trace_length_at_row,
            self.constant_values.len(),
            "Inconsistent trace at row {trace_length_at_row}"
        );

        let c = if PREPROCESSING_ONLY {
            self.alloc(None)
        } else {
            let a_value = self.get_variable_value(a);
            let b_value = self.get_variable_value(b);
            let c_value = match op {
                Op::Add => {
                    self.selector_addition.push(Fr::one());
                    self.selector_multiplication.push(Fr::zero());

                    let mut result = a_value;
                    result.add_assign(&b_value);

                    result
                }
                Op::Mul => {
                    self.selector_addition.push(Fr::zero());
                    self.selector_multiplication.push(Fr::one());

                    let mut result = a_value;
                    result.mul_assign(&b_value);

                    result
                }
            };

            self.alloc(Some(c_value))
        };

        self.witness_colum_a.push(a);
        self.witness_colum_b.push(b);
        self.witness_colum_c.push(c);

        self.constant_values.push(Fr::zero());

        self.num_rows += 1;

        c
    }

    pub fn get_variable_value(&self, var: Variable) -> Fr {
        self.get_variable_ref(var).clone()
    }

    pub fn get_variable_ref(&self, var: Variable) -> &Fr {
        match var {
            Variable::Visible(idx) => self
                .variable_storage
                .get(idx as usize)
                .expect("Variable isn't in the storage"),
            Variable::NonVisible(idx) => self
                .witness_variable_storage
                .get(idx as usize)
                .expect("Witness Variable {:idx} isn't in the storage"),
            Variable::PublicInput(idx) => self
                .public_input_storage
                .get(idx as usize)
                .expect("Variable isn't in the storage"),
        }
    }

    fn verify_constraint_at_row(&self, row: usize) {
        let q_add = self.selector_addition.get(row).expect(&format!(
            "value of addition selector at row {row} is missing"
        ));
        let q_mul = self.selector_multiplication.get(row).expect(&format!(
            "value of selector multiplication a at row {row} is missing"
        ));
        let q_const = self
            .constant_values
            .get(row)
            .expect(&format!("value of constant value at row {row} is missing"));

        let a_var = self
            .witness_colum_a
            .get(row)
            .expect(&format!("value of witness a at row {row} is missing"));
        let b_var = self
            .witness_colum_b
            .get(row)
            .expect(&format!("value of witness a at row {row} is missing"));
        let c_var = self
            .witness_colum_c
            .get(row)
            .expect(&format!("value of witness a at row {row} is missing"));

        let a = self.get_variable_value(*a_var);
        let b = self.get_variable_value(*b_var);
        let c = self.get_variable_value(*c_var);

        let mut sum = a.clone();
        sum.add_assign(&b);
        sum.mul_assign(q_add);

        let mut second_term = a.clone();
        second_term.mul_assign(&b);
        second_term.mul_assign(q_mul);

        sum.sub_assign(&c);
        sum.add_assign(&second_term);
        sum.add_assign(&q_const);

        assert!(
            sum.is_zero(),
            "Constraint evaluates to a non-zero value at row {row}",
        )
    }

    fn into_prover_witnesses(self) -> ProverWitnesses<A> {
        assert!(PREPROCESSING_ONLY == false);
        let num_rows = self.witness_colum_a.len();
        let domain_size = (num_rows + 1).next_power_of_two();

        let mut prover_witness_column_a = Vec::with_capacity_in(domain_size, A::default());
        let mut prover_witness_column_b = Vec::with_capacity_in(domain_size, A::default());
        let mut prover_witness_column_c = Vec::with_capacity_in(domain_size, A::default());

        for ((a_var, b_var), c_var) in self
            .witness_colum_a
            .iter()
            .zip(self.witness_colum_b.iter())
            .zip(self.witness_colum_c.iter())
        {
            prover_witness_column_a.push(self.get_variable_value(*a_var));
            prover_witness_column_b.push(self.get_variable_value(*b_var));
            prover_witness_column_c.push(self.get_variable_value(*c_var));
        }

        assert_eq!(prover_witness_column_a.len(), num_rows);
        assert_eq!(prover_witness_column_b.len(), num_rows);
        assert_eq!(prover_witness_column_c.len(), num_rows);

        for _ in num_rows..domain_size {
            prover_witness_column_a.push(Fr::zero());
            prover_witness_column_b.push(Fr::zero());
            prover_witness_column_c.push(Fr::zero());
        }

        // ProverWitnesses {
        //     witness_column_a: prover_witness_column_a,
        //     witness_column_b: prover_witness_column_b,
        //     witness_column_c: prover_witness_column_c,
        // }

        ProverWitnesses([
            prover_witness_column_a,
            prover_witness_column_b,
            prover_witness_column_c,
        ])
    }

    fn into_preprocessing(self) -> Preprocessing<A> {
        let num_rows = self.witness_colum_a.len();
        let domain_size = (num_rows + 1).next_power_of_two();

        let SimpleConstraintSystem {
            mut selector_addition,
            mut selector_multiplication,
            mut constant_values,
            ..
        } = self;

        assert_eq!(selector_addition.len(), num_rows);
        assert_eq!(selector_multiplication.len(), num_rows);
        assert_eq!(constant_values.len(), num_rows);

        for _ in num_rows..domain_size {
            selector_addition.push(Fr::zero());
            selector_multiplication.push(Fr::zero());
            constant_values.push(Fr::zero());
        }

        let permutation_column_a = Vec::with_capacity_in(domain_size, A::default());
        let permutation_column_b = Vec::with_capacity_in(domain_size, A::default());
        let permutation_column_c = Vec::with_capacity_in(domain_size, A::default());
        unimplemented!("copy constraints");

        // Preprocessing {
        //     selector_addition: selector_addition,
        //     selector_multiplication: selector_multiplication,
        //     constant_values: constant_values,
        //     permutation_column_a,
        //     permutation_column_b,
        //     permutation_column_c,
        // }

        Preprocessing([
            selector_addition,
            selector_multiplication,
            constant_values,
            permutation_column_a,
            permutation_column_b,
            permutation_column_c,
        ])
    }

    fn resolve_copy_variables<B>(&mut self)
    where
        B: Allocator + Default,
    {

        // TODO: permute variables
    }
}

pub fn arithmetize_simple_computation<A>(cs: &mut SimpleConstraintSystem<A>)
where
    A: Allocator + Default,
{
    use rand::Rand;
    let rng = &mut rand::thread_rng();

    {
        // addition

        let a_value = Fr::rand(rng);
        let b_value = Fr::rand(rng);
        let mut c_value = a_value.clone();
        c_value.add_assign(&b_value);

        let a = cs.alloc(Some(a_value));
        let b = cs.alloc(Some(b_value));

        let c_var = cs.add(a, b);
        assert_eq!(c_value, cs.get_variable_value(c_var));
    }
    {
        // multiplication

        let a_value = Fr::rand(rng);
        let b_value = Fr::rand(rng);
        let mut c_value = a_value.clone();
        c_value.mul_assign(&b_value);

        let a = cs.alloc(Some(a_value));
        let b = cs.alloc(Some(b_value));

        let c_var = cs.mul(a, b);
        assert_eq!(c_value, cs.get_variable_value(c_var));
    }
}

#[test]
fn test_simple_arithmetization() {
    let mut cs = SimpleConstraintSystem::<std::alloc::Global>::new(1 << 2);
    arithmetize_simple_computation(&mut cs);
    cs.verify_constraint_at_row(0);
    cs.verify_constraint_at_row(1);
}
