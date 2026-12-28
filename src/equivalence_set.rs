use std::fmt::Error;

use crate::circuit::Circuit;

#[derive(Debug, Clone)]
pub struct EquivalenceSet {
    circuits: Vec<Circuit>,
}

impl EquivalenceSet {
    pub fn single_circuit(circuit: Circuit) -> Self {
        Self {
            circuits: vec![circuit],
        }
    }

    // only call once it's been verified that the candidate set is equivalent to self
    fn absorb_unchecked(&mut self, mut candidate_set: Self){
        self.circuits.append(&mut candidate_set.circuits);
    }

    pub fn try_absorb_brute_force(&mut self, candidate_set: Self) -> Result<(), Error> {
        let num_bits_in_usize = usize::BITS as usize;
        let permissible_num_inputs = num_bits_in_usize - 1;
        let candidate = &candidate_set.circuits[0];
        if candidate.num_inputs() > permissible_num_inputs {
            // too large to absorb through brute force, try another tactic
            return Err(Error {});
        }
        let member = &self.circuits[0];
        if member.num_inputs() != candidate.num_inputs() {
            return Err(Error {});
        }
        let num_inputs = candidate.num_inputs();

        for input_bits in 0..1usize << num_inputs {
            let bit_array: Vec<_> = (0..num_inputs)
                .map(|bit_idx| (input_bits & 1 << bit_idx) != 0)
                .collect();

            let candidate_output = candidate.compute(&bit_array)?;
            let member_output = member.compute(&bit_array)?;

            if candidate_output != member_output {
                return Err(Error {});
            }
        }

        self.absorb_unchecked(candidate_set);
        Ok(())
    }

    pub fn try_absorb_structural_eq(&mut self, candidate_set: Self, index_pair: (usize, usize)) -> Result<(), Error> {
        let (self_idx, candidate_set_idx) = index_pair;
        if self_idx >= self.circuits.len() || candidate_set_idx >= candidate_set.circuits.len(){
            return Err(Error{});
        }

        let member_circuit = &self.circuits[self_idx];
        let candidate_circuit = &candidate_set.circuits[candidate_set_idx];

        if member_circuit != candidate_circuit{
            return Err(Error{});
        }
        println!("passed equality check: {:?} == {:?}",member_circuit, candidate_circuit);
        
        self.absorb_unchecked(candidate_set);

        Ok(())
    }

    pub fn from_addition(
        left: &Self,
        right: &Self,
        index_pairs: Vec<(usize, usize)>,
    ) -> Result<Self, Error> {
        let mut new_circuits = vec![];
        for (left_idx, right_idx) in index_pairs {
            if left_idx >= left.circuits.len() || right_idx >= right.circuits.len() {
                return Err(Error {});
            }
            new_circuits.push(left.circuits[left_idx].clone() + right.circuits[right_idx].clone());
        }

        Ok(Self {
            circuits: new_circuits,
        })
    }

    pub fn from_io_reorder(
        original: &Self,
        input_old_location_to_new: Vec<usize>,
        output_old_location_to_new: Vec<usize>,
        indices: Vec<usize>,
    ) -> Result<Self, Error> {
        let mut new_circuits = vec![];
        for idx in indices {
            let mut new_circuit = original.circuits[idx].clone();
            new_circuit.io_reorder(&input_old_location_to_new, &output_old_location_to_new)?;
            new_circuits.push(new_circuit);
        }

        Ok(Self {
            circuits: new_circuits,
        })
    }

    pub fn from_io_connect(
        original: &Self,
        input: usize,
        output: usize,
        indices: Vec<usize>,
    ) -> Result<Self, Error> {
        let mut new_circuits = vec![];
        for idx in indices {
            let mut new_circuit = original.circuits[idx].clone();
            new_circuit.io_connect(input, output);
            new_circuits.push(new_circuit);
        }

        Ok(Self {
            circuits: new_circuits,
        })
    }
}
