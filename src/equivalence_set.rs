use std::fmt::Error;

use crate::circuit::Circuit;

pub struct EquivalenceSet {
    circuits: Vec<Circuit>,
}

impl EquivalenceSet {
    pub fn single_circuit(circuit: Circuit) -> Self {
        Self {
            circuits: vec![circuit],
        }
    }

    pub fn try_absorb(&mut self, candidate: Circuit) -> Result<(), Error> {
        let num_bits_in_usize = size_of::<usize>() * 8;
        let permissible_num_inputs = num_bits_in_usize - 1;
        if candidate.num_inputs() > permissible_num_inputs {
            // too small to absorb through brute force, try another tactic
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

        Ok(())
    }
}
