use std::{
    fmt::{Debug, Error},
    vec,
};

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub enum Wire {
    GateOutput(usize),
    InputIdx(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    And,
    Not,
}

#[derive(Debug, Clone)]
pub struct Gate {
    operands: Vec<Wire>,
    operation: Op,
}

impl Gate {
    pub fn get_operands(&self) -> Vec<Wire> {
        self.operands.clone()
    }

    pub fn get_operation(&self) -> Op {
        self.operation
    }

    pub fn fan_in(&self) -> usize {
        self.operands.len()
    }

    pub fn compute(&self, inputs: &[bool]) -> Result<bool, Error> {
        if inputs.len() != self.operands.len() {
            return Err(Error {});
        }

        let result = match self.operation {
            Op::And => inputs[0] & inputs[1],
            Op::Not => !inputs[0],
        };
        Ok(result)
    }

    pub fn rewire_operand(&mut self, operand_idx: usize, new_wire: Wire) {
        self.operands[operand_idx] = new_wire;
    }

    pub fn new(operation: Op) -> Self {
        let operands = match operation {
            Op::And => {
                vec![Wire::InputIdx(0), Wire::InputIdx(1)]
            }
            Op::Not => {
                vec![Wire::InputIdx(0)]
            }
        };

        Self {
            operands,
            operation,
        }
    }
}
