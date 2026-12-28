use crate::circuit::Circuit;

pub struct EquivalenceSet{
    circuits: Vec<Circuit>
}

impl EquivalenceSet{
    pub fn single_circuit(circuit: Circuit)->Self{
        Self{circuits: vec![circuit]}
    }
}