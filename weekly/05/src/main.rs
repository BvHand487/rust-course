#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OperationMode {
    Strict,
    Lenient,
}

#[derive(Debug, Clone)]
pub struct Signal {
    pub id: usize,
    pub payload: i32,
    pub mode: OperationMode,
}

pub trait Node {
    type Output;

    fn evaluate(&self, signal: &Signal) -> Option<Self::Output>;

    fn version(&self) -> &str {
        "1.0.0"
    }
}

struct ThresholdGate {
    limit: i32,
}

impl Node for ThresholdGate {
    type Output = i32;

    fn evaluate(&self, signal: &Signal) -> Option<Self::Output> {
        match signal.mode {
            OperationMode::Strict => {
                if signal.payload > self.limit {
                    Some(signal.payload)
                } else {
                    None
                }
            }
            OperationMode::Lenient => {
                if signal.payload >= self.limit {
                    Some(signal.payload)
                } else {
                    None
                }
            }
        }
    }
}

struct DiagnosticProbe;

impl Node for DiagnosticProbe {
    type Output = String;

    fn evaluate(&self, signal: &Signal) -> Option<Self::Output> {
        if signal.payload % 2 == 0 {
            Some(format!("SIGNAL_OK_{}", signal.id))
        } else {
            None
        }
    }

    fn version(&self) -> &str {
        "2.1-beta"
    }
}

pub fn process_signal_stream<N: Node>(node: &N, signals: &[Signal]) -> Vec<N::Output> {
    let mut outputs = Vec::new();

    for sig in signals {
        if let Some(value) = node.evaluate(sig) {
            outputs.push(value);
        }
    }

    outputs
}

fn main() {
    let signals = vec![
        Signal {
            id: 1,
            payload: 5,
            mode: OperationMode::Strict,
        },
        Signal {
            id: 2,
            payload: 5,
            mode: OperationMode::Lenient,
        },
        Signal {
            id: 3,
            payload: 8,
            mode: OperationMode::Strict,
        },
    ];

    let gate = ThresholdGate { limit: 5 };
    let gate_outputs = process_signal_stream(&gate, &signals);
    println!("Results: {:?}", gate_outputs); // [5, 8]

    let probe = DiagnosticProbe;
    let probe_outputs = process_signal_stream(&probe, &signals);
    println!("Results: {:?}", probe_outputs); // ["SIGNAL_OK_3"]
}
