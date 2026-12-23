use crate::gate::{Gate, Wire};

#[derive(Debug)]
pub struct Circuit {
    gates: Vec<Box<dyn Gate>>,
    outputs: Vec<usize>,
    num_inputs: usize,
}

impl Circuit {
    pub fn single_gate<T: Gate + 'static>() -> Self
    where
        T: Sized,
    {
        let gate = T::new((0..T::type_fan_in()).map(Wire::InputIdx).collect());
        return Self { gates: vec![Box::new(gate)], outputs: vec![0], num_inputs: 2 };
    }

    pub fn combine(left: Self, right: Self)->Self{
        let Self { gates: left_gates, outputs: left_outputs, num_inputs: left_num_inputs } = left;
        let Self { gates: right_gates, outputs: right_outputs, num_inputs: right_num_inputs } = right;

        let left_num_gates = left_gates.len();
        let right_gates_after_combination = right_gates.into_iter().map(|mut gate_box|{
            for (input_idx, old_wire) in gate_box.as_ref().get_operands().into_iter().enumerate(){
                let new_wire = match old_wire{
                    Wire::GateOutput(old_gate) => Wire::GateOutput(old_gate + left_num_gates),
                    Wire::InputIdx(old_input) => Wire::InputIdx(old_input + left_num_inputs),
                };
                gate_box.as_mut().rewire_input(input_idx, new_wire);
            }

            return gate_box; 
        });
        let right_outputs_after_combination = right_outputs.into_iter().map(|gate_idx_right|{gate_idx_right+left_num_gates});

        return Self{
            gates: left_gates.into_iter().chain(right_gates_after_combination).collect(),
            outputs: left_outputs.into_iter().chain(right_outputs_after_combination).collect(),
            num_inputs: left_num_inputs+right_num_inputs,
        };
    }
}
