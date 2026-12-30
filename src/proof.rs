use std::fmt::Error;

use crate::{circuit::Circuit, equivalence_set::EquivalenceSet, gate::Op};

#[derive(Clone)]
pub enum Instruction {
    NewEqSetSingleGateCircuit(Op),                      // args: (operation)
    NewEqSetFanOutCircuit(usize),                       // args: (num_outputs)
    NewEqSetFromAdd(usize, usize, Vec<(usize, usize)>), // args: (left_eqset_idx, right_eqset_idx, index_pairs_to_add)
    EqSetIOConnect(usize, usize, usize),                // args: (eqset_idx, input, output)
    EqSetIOReorder(usize, Vec<usize>, Vec<usize>), // args: (eqset_idx, old_to_new_inputs, old_to_new_outputs)
    EqSetAbsorbBruteForce(usize, usize),           // args: (absorber_idx, absorbee_idx)
    EqSetAbsorbStructural(usize, usize, (usize, usize)),           // args: (absorber_idx, absorbee_idx, index_pair)
}

fn execute(instr: Instruction, eqsets: &mut Vec<EquivalenceSet>) -> Result<(), Error> {
    match instr {
        Instruction::NewEqSetSingleGateCircuit(operation) => eqsets.push(
            EquivalenceSet::single_circuit(Circuit::single_gate(operation)),
        ),
        Instruction::NewEqSetFanOutCircuit(num_outputs) => {
            eqsets.push(EquivalenceSet::single_circuit(Circuit::fanout(num_outputs)))
        }
        Instruction::NewEqSetFromAdd(left_eqset_idx, right_eqset_idx, index_pairs_to_add) => eqsets
            .push(EquivalenceSet::from_addition(
                &eqsets[left_eqset_idx],
                &eqsets[right_eqset_idx],
                index_pairs_to_add,
            )?),
        Instruction::EqSetIOConnect(eqset_idx, input, output) => eqsets[eqset_idx].io_connect(input, output)?,
        Instruction::EqSetIOReorder(eqset_idx, old_to_new_inputs, old_to_new_outputs) => eqsets[eqset_idx].io_reorder(old_to_new_inputs, old_to_new_outputs)?,
        Instruction::EqSetAbsorbBruteForce(absorber_idx, absorbee_idx) => {
            let absorbee = eqsets[absorbee_idx].clone();
            eqsets[absorber_idx].try_absorb_brute_force(absorbee)?
        },
        Instruction::EqSetAbsorbStructural(absorber_idx, absorbee_idx, index_pair) => {
            let absorbee = eqsets[absorbee_idx].clone();
            eqsets[absorber_idx].try_absorb_structural_eq(absorbee, index_pair)?
        },
    }

    Ok(())
}

#[derive(Clone)]
pub struct Proof {
    pub instructions: Vec<Instruction>,
    pub eqset_idx: usize,
    pub left_circuit_idx: usize,
    pub right_circuit_idx: usize,
}

impl Proof{
    // returns OK if proof works, error on invalid proof
    pub fn verify_eq(self, left: Circuit, right: Circuit)->Result<(),Error>{
        let left_eqset = EquivalenceSet::single_circuit(left);
        let right_eqset = EquivalenceSet::single_circuit(right);

        let mut state_eqsets = vec![];

        for instr in &self.instructions{
            execute(instr.clone(), &mut state_eqsets)?;
        }

        state_eqsets[self.eqset_idx].try_absorb_structural_eq(left_eqset, (self.left_circuit_idx, 0))?;
        state_eqsets[self.eqset_idx].try_absorb_structural_eq(right_eqset, (self.right_circuit_idx, 0))?;

        Ok(())
    }
}
