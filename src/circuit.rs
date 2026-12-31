use std::{
    collections::{HashSet, VecDeque},
    fmt::Error,
    ops::Add,
};

use crate::{
    gate::{Gate, Op, Wire},
    utils::{is_permutation, permute_checked, reverse_permutation_checked},
};

#[derive(Debug, Clone)]
pub struct Circuit {
    gates: Vec<Gate>,
    outputs: Vec<Wire>,
    num_inputs: usize,
}

impl Add for Circuit {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let Self {
            gates: left_gates,
            outputs: left_outputs,
            num_inputs: left_num_inputs,
        } = self;
        let Self {
            gates: right_gates,
            outputs: right_outputs,
            num_inputs: right_num_inputs,
        } = rhs;

        let left_num_gates = left_gates.len();
        let right_gates_after_combination = right_gates.into_iter().map(|mut gate| {
            for (input_idx, old_wire) in gate.get_operands().into_iter().enumerate() {
                let new_wire = match old_wire {
                    Wire::GateOutput(old_gate) => Wire::GateOutput(old_gate + left_num_gates),
                    Wire::InputIdx(old_input) => Wire::InputIdx(old_input + left_num_inputs),
                };
                gate.rewire_operand(input_idx, new_wire);
            }

            gate
        });

        let right_outputs_after_combination =
            right_outputs
                .into_iter()
                .map(|wire_right| match wire_right {
                    Wire::InputIdx(input_idx) => Wire::InputIdx(input_idx + left_num_inputs),
                    Wire::GateOutput(gate_idx) => Wire::GateOutput(gate_idx + left_num_gates),
                });

        Self {
            gates: left_gates
                .into_iter()
                .chain(right_gates_after_combination)
                .collect(),
            outputs: left_outputs
                .into_iter()
                .chain(right_outputs_after_combination)
                .collect(),
            num_inputs: left_num_inputs + right_num_inputs,
        }
    }
}

impl PartialEq for Circuit {
    // I/O structural equality
    fn eq(&self, other: &Self) -> bool {
        if self.outputs.len() != other.outputs.len() || self.num_inputs != other.num_inputs {
            return false;
        }

        let zipped_outputs = self
            .outputs
            .iter()
            .copied()
            .zip(other.outputs.iter().copied());
        let mut wires_queue = VecDeque::new();
        let mut enqueued_wires = HashSet::new();
        for output_pair in zipped_outputs {
            wires_queue.push_back(output_pair);
            enqueued_wires.insert(output_pair);
        }

        while let Some(wire_pair) = wires_queue.pop_front() {
            let found_discrepancy = match wire_pair {
                (Wire::InputIdx(_), Wire::GateOutput(_)) => true,
                (Wire::GateOutput(_), Wire::InputIdx(_)) => true,
                (Wire::InputIdx(self_input_idx), Wire::InputIdx(other_input_idx)) => {
                    self_input_idx != other_input_idx
                }
                (Wire::GateOutput(self_gate_idx), Wire::GateOutput(other_gate_idx)) => {
                    let self_gate = &self.gates[self_gate_idx];
                    let other_gate = &other.gates[other_gate_idx];

                    if self_gate.get_operation() != other_gate.get_operation() {
                        true
                    } else {
                        let self_operands = self_gate.get_operands();
                        let other_operands = other_gate.get_operands();
                        let zipped_operands =
                            self_operands.into_iter().zip(other_operands.into_iter());
                        for operands_pair in zipped_operands {
                            if !enqueued_wires.contains(&operands_pair) {
                                wires_queue.push_back(operands_pair);
                                enqueued_wires.insert(operands_pair);
                            }
                        }
                        false
                    }
                }
            };

            if found_discrepancy {
                return false;
            }
        }
        true
    }
}

impl Circuit {
    pub fn fanout(num_outputs: usize) -> Self {
        Self {
            gates: vec![],
            outputs: vec![Wire::InputIdx(0); num_outputs],
            num_inputs: 1,
        }
    }

    pub fn dead_end() -> Self {
        Self::fanout(0)
    }

    pub fn single_wire() -> Self {
        Self::fanout(1)
    }

    pub fn single_gate(operation: Op) -> Self {
        let gate = Gate::new(operation);
        let num_inputs = gate.fan_in();
        Self {
            gates: vec![gate],
            outputs: vec![Wire::GateOutput(0)],
            num_inputs,
        }
    }

    pub fn num_inputs(&self) -> usize {
        self.num_inputs
    }

    pub fn compute(&self, inputs: &[bool]) -> Result<Vec<bool>, Error> {
        if inputs.len() != self.num_inputs {
            return Err(Error {});
        }

        let mut gate_idx_stack: Vec<_> = self
            .outputs
            .iter()
            .filter_map(|wire| match wire {
                Wire::InputIdx(_) => None,
                Wire::GateOutput(gate_idx) => Some(*gate_idx),
            })
            .collect();

        let mut gate_to_value = vec![None; self.gates.len()];
        let mut gate_to_next_unpushed_input = vec![0; self.gates.len()];

        while !gate_idx_stack.is_empty() {
            let top_gate_idx = *gate_idx_stack.last().expect("stack nonempty");

            let top_gate = &self.gates[top_gate_idx];

            let next_unpushed_input = gate_to_next_unpushed_input[top_gate_idx];
            if next_unpushed_input == top_gate.fan_in() {
                // collect inputs and compute
                let this_gate_input_values: Vec<_> = top_gate
                    .get_operands()
                    .into_iter()
                    .map(|wire| match wire {
                        Wire::InputIdx(input_idx) => inputs[input_idx],
                        Wire::GateOutput(gate_idx) => {
                            gate_to_value[gate_idx].expect("must have been computed by now")
                        }
                    })
                    .collect();

                gate_to_value[top_gate_idx] = Some(top_gate.compute(&this_gate_input_values)?);
                gate_idx_stack.pop();
            } else {
                // evaluate whether the next input has already been computed or should be added to the stack
                let next_input_wire = top_gate.get_operands()[next_unpushed_input];

                match next_input_wire {
                    Wire::InputIdx(_) => (),
                    Wire::GateOutput(gate_idx) => {
                        if gate_to_value[gate_idx].is_none() {
                            gate_idx_stack.push(gate_idx);
                        }
                    }
                }

                gate_to_next_unpushed_input[top_gate_idx] += 1;
            }
        }

        let output_values =
            self.outputs
                .iter()
                .map(|output_wire| match output_wire {
                    Wire::InputIdx(input_idx) => inputs[*input_idx],
                    Wire::GateOutput(gate_idx) => gate_to_value[*gate_idx]
                        .expect("all output gate values computed by this point"),
                })
                .collect();

        Ok(output_values)
    }

    fn depends_on(&self, input_idx: usize, output_idx: usize) -> bool {
        let output_wire = self.outputs[output_idx];

        let mut queue = VecDeque::new();
        let mut enqueued_wires = HashSet::new();
        queue.push_back(output_wire);
        enqueued_wires.insert(output_wire);
        while let Some(wire) = queue.pop_front() {
            let found_desired_input = match wire {
                Wire::InputIdx(this_wire_input_idx) => this_wire_input_idx == input_idx,
                Wire::GateOutput(this_wire_gate_idx) => {
                    for operand in self.gates[this_wire_gate_idx].get_operands() {
                        if !enqueued_wires.contains(&operand) {
                            queue.push_back(operand);
                            enqueued_wires.insert(operand);
                        }
                    }
                    false
                }
            };

            if found_desired_input {
                return true;
            }
        }

        false
    }

    pub fn io_connect(&mut self, input_idx_being_replaced: usize, output_idx: usize) -> Result<(), Error> {
        // check valid indices
        if input_idx_being_replaced >= self.num_inputs || output_idx >= self.outputs.len() {
            return Err(Error {});
        }
        // check if we would be creating a cycle
        if self.depends_on(input_idx_being_replaced, output_idx) {
            return Err(Error {});
        }

        let output_wire_replacing_input = self.outputs[output_idx];

        // rewire anywhere that uses this input to the result of the output
        for gate in &mut self.gates {
            for (operand_idx, operand) in gate.get_operands().into_iter().enumerate() {
                if let Wire::InputIdx(this_input_idx) = operand {
                    if this_input_idx == input_idx_being_replaced {
                        gate.rewire_operand(operand_idx, output_wire_replacing_input);
                    }
                }
            }
        }

        for output in &mut self.outputs {
            if let Wire::InputIdx(this_input_idx) = *output {
                if this_input_idx == input_idx_being_replaced {
                    *output = output_wire_replacing_input;
                }
            }
        }

        // shift input indices
        for gate in &mut self.gates {
            for (operand_idx, operand) in gate.get_operands().into_iter().enumerate() {
                if let Wire::InputIdx(this_input_idx) = operand {
                    if this_input_idx > input_idx_being_replaced {
                        gate.rewire_operand(operand_idx, Wire::InputIdx(this_input_idx-1));
                    }
                }
            }
        }

        for output in &mut self.outputs {
            if let Wire::InputIdx(this_input_idx) = *output {
                if this_input_idx > input_idx_being_replaced {
                    *output = Wire::InputIdx(this_input_idx-1);
                }
            }
        }
        self.num_inputs -= 1;

        // shift output indices
        self.outputs.remove(output_idx);

        Ok(())
    }

    pub fn io_reorder(
        &mut self,
        input_old_location_to_new: &[usize],
        output_old_location_to_new: &[usize],
    ) -> Result<(), Error> {
        if input_old_location_to_new.len() != self.num_inputs
            || output_old_location_to_new.len() != self.outputs.len()
        {
            return Err(Error {});
        }

        if !is_permutation(input_old_location_to_new) || !is_permutation(output_old_location_to_new)
        {
            return Err(Error {});
        }

        // have all InputIdx uses point to the correct input index after reordering

        for gate in &mut self.gates {
            for (operand_idx, operand) in gate.get_operands().into_iter().enumerate() {
                if let Wire::InputIdx(input_idx) = operand {
                    gate.rewire_operand(
                        operand_idx,
                        Wire::InputIdx(input_old_location_to_new[input_idx]),
                    );
                }
            }
        }

        for output in &mut self.outputs {
            if let Wire::InputIdx(input_idx) = output {
                *output = Wire::InputIdx(input_old_location_to_new[*input_idx]);
            }
        }

        // reorder outputs
        let output_new_location_to_old = reverse_permutation_checked(output_old_location_to_new)?;
        let new_outputs = permute_checked(&self.outputs, &output_new_location_to_old)?;
        self.outputs = new_outputs;

        Ok(())
    }
}
