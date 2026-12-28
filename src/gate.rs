use std::fmt::{Debug, Error};

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub enum Wire {
    GateOutput(usize),
    InputIdx(usize),
}

pub trait Gate: Debug{
    fn get_operands(&self) -> Vec<Wire>;

    fn compute(&self, input_values: &[bool]) -> bool;

    fn new(inputs: Vec<Wire>) -> Result<Self,Error>
    where
        Self: Sized;

    fn rewire_operand(&mut self, operand_idx: usize, new_wire: Wire);

    fn fan_in(&self) -> usize {
        self.get_operands().len()
    }

    fn type_fan_in() -> usize
    where
        Self: Sized;
}

#[derive(Debug, Clone)]
pub struct AndGate {
    operands: [Wire; 2],
}

impl Gate for AndGate {
    fn get_operands(&self) -> Vec<Wire> {
        self.operands.to_vec()
    }

    fn compute(&self, inputs: &[bool]) -> bool {
        inputs[0] & inputs[1]
    }

    fn rewire_operand(&mut self, operand_idx: usize, new_wire: Wire) {
        self.operands[operand_idx] = new_wire;
    }

    fn new(inputs: Vec<Wire>) -> Result<Self, Error> {
        if inputs.len() != 2{
            return Err(Error{});
        }
        
        Ok(Self {
            operands: inputs.try_into().expect("length checked")
        })
    }

    fn type_fan_in() -> usize {
        2
    }
}
