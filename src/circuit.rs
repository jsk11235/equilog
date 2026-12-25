use std::{
    collections::{HashSet, VecDeque},
    fmt::Error,
};

use crate::gate::{Gate, Wire};

#[derive(Debug)]
pub struct Circuit {
    gates: Vec<Box<dyn Gate>>,
    outputs: Vec<Wire>,
    num_inputs: usize,
}

impl Circuit {
    pub fn single_gate<T: Gate + Sized + 'static>() -> Self {
        let gate = T::new((0..T::type_fan_in()).map(Wire::InputIdx).collect());
        Self {
            gates: vec![Box::new(gate)],
            outputs: vec![Wire::GateOutput(0)],
            num_inputs: 2,
        }
    }

    pub fn combine(left: Self, right: Self) -> Self {
        let Self {
            gates: left_gates,
            outputs: left_outputs,
            num_inputs: left_num_inputs,
        } = left;
        let Self {
            gates: right_gates,
            outputs: right_outputs,
            num_inputs: right_num_inputs,
        } = right;

        let left_num_gates = left_gates.len();
        let right_gates_after_combination = right_gates.into_iter().map(|mut gate_box| {
            for (input_idx, old_wire) in gate_box.as_ref().get_operands().into_iter().enumerate() {
                let new_wire = match old_wire {
                    Wire::GateOutput(old_gate) => Wire::GateOutput(old_gate + left_num_gates),
                    Wire::InputIdx(old_input) => Wire::InputIdx(old_input + left_num_inputs),
                };
                gate_box.as_mut().rewire_operand(input_idx, new_wire);
            }

            gate_box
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

            let top_gate = self.gates[top_gate_idx].as_ref();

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

                gate_to_value[top_gate_idx] = Some(top_gate.compute(&this_gate_input_values));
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
        match output_wire {
            Wire::InputIdx(this_output_input_idx) => this_output_input_idx == input_idx,
            Wire::GateOutput(this_output_gate_idx) => {
                let mut queue = VecDeque::new();
                let mut enqueued_gates = vec![false; self.gates.len()];
                queue.push_back(this_output_gate_idx);
                enqueued_gates[this_output_gate_idx] = true;

                while let Some(gate_idx) = queue.pop_back() {
                    let found_input_in_operands = self.gates[gate_idx]
                        .get_operands()
                        .into_iter()
                        .map(|operand| match operand {
                            Wire::InputIdx(this_input_idx) => this_input_idx == input_idx,
                            Wire::GateOutput(this_gate_idx) => {
                                if !enqueued_gates[this_gate_idx] {
                                    queue.push_back(this_gate_idx);
                                    enqueued_gates[this_gate_idx] = true;
                                }
                                false
                            }
                        })
                        .reduce(|a, b| a | b)
                        .expect("every gate has >0 operands");

                    if found_input_in_operands {
                        return true;
                    }
                }
                return false;
            }
        }
    }

    pub fn io_connect(&mut self, input_idx: usize, output_idx: usize)->Result<(),Error> {
        // check if we would be creating a cycle
        if self.depends_on(input_idx, output_idx){
            return Err(Error{});
        }

        let output_wire = self.outputs[output_idx];
        self.gates.iter_mut().for_each(|gate_box| {
            gate_box
                .get_operands()
                .into_iter()
                .enumerate()
                .for_each(|(operand_idx, operand)| match operand {
                    Wire::GateOutput(_) => {}
                    Wire::InputIdx(this_input_idx) => {
                        if this_input_idx == input_idx {
                            gate_box.rewire_operand(operand_idx, output_wire);
                        } else if this_input_idx > input_idx {
                            gate_box
                                .rewire_operand(operand_idx, Wire::InputIdx(this_input_idx - 1));
                        }
                    }
                });
        });
        self.num_inputs -= 1;
        self.outputs.remove(output_idx);

        Ok(())
    }
}
