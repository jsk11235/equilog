use std::fmt::Debug;

#[derive(Clone, Debug)]
pub enum Wire{
    GateOutput(usize),
    InputIdx(usize)
}

pub trait Gate: Debug{
    fn get_operands(&self)->Vec<Wire>;

    fn compute(&self, input_values: &[bool])->bool;

    fn new(inputs: Vec<Wire>)->Self where Self: Sized;

    fn rewire_input(&mut self, input_idx: usize, new_wire: Wire);

    fn fan_in(&self)->usize{
        return self.get_operands().len();
    }

    fn type_fan_in()->usize where Self: Sized;
}

#[derive(Debug)]
pub struct AndGate{
    operands: [Wire; 2]
}

impl AndGate  {
    pub fn new(operands: [Wire; 2])->Self{
        AndGate { operands }
    }
}

impl Gate for AndGate{
    fn get_operands(&self)->Vec<Wire> {
        self.operands.to_vec()
    }

    fn compute(&self, inputs: &[bool])->bool{
        return inputs[0] & inputs[1];
    }

    fn rewire_input(&mut self, input_idx: usize, new_wire: Wire){
        self.operands[input_idx] = new_wire;
    }

    fn new(inputs: Vec<Wire>)->Self {
        Self{
            operands: inputs.try_into().unwrap()
        }
    }

    fn type_fan_in()->usize {
        return 2
    }
}
