//! A small neural network that learns the shape of a ring, with values that know how they were computed.

use std::cell::Cell;
use std::collections::HashSet;
use std::ops::{Add, Mul, Sub};
use std::rc::Rc;

/// A number, and how much it changes with each of the values that it was made from.
struct Node {
    data: Cell<f64>,
    slope: Cell<f64>,
    sources: Vec<(Value, f64)>,
}

#[derive(Clone)]
struct Value(Rc<Node>);

impl Value {
    fn new(data: f64) -> Value {
        Value::made_of(data, vec![])
    }

    fn made_of(data: f64, sources: Vec<(Value, f64)>) -> Value {
        Value(Rc::new(Node { data: Cell::new(data), slope: Cell::new(0.0), sources }))
    }

    fn data(&self) -> f64 {
        self.0.data.get()
    }

    fn tanh(&self) -> Value {
        let result = self.data().tanh();
        Value::made_of(result, vec![(self.clone(), 1.0 - result * result)])
    }

    /// Finds the slope of all values behind this one, which is how much each of them changes it.
    fn spread(&self) -> usize {
        fn visit<'a>(value: &'a Value, seen: &mut HashSet<*const Node>, order: &mut Vec<&'a Node>) {
            seen.insert(Rc::as_ptr(&value.0));
            for (source, _) in &value.0.sources {
                if !seen.contains(&Rc::as_ptr(&source.0)) {
                    visit(source, seen, order);
                }
            }
            order.push(&value.0);
        }

        let mut order = vec![];
        visit(self, &mut HashSet::new(), &mut order);
        self.0.slope.set(1.0);
        for node in order.iter().rev() {
            for (source, slope) in &node.sources {
                source.0.slope.set(source.0.slope.get() + slope * node.slope.get());
            }
        }
        order.len()
    }
}

impl Add for &Value {
    type Output = Value;
    fn add(self, other: &Value) -> Value {
        Value::made_of(self.data() + other.data(), vec![(self.clone(), 1.0), (other.clone(), 1.0)])
    }
}

impl Sub for &Value {
    type Output = Value;
    fn sub(self, other: &Value) -> Value {
        Value::made_of(self.data() - other.data(), vec![(self.clone(), 1.0), (other.clone(), -1.0)])
    }
}

impl Mul for &Value {
    type Output = Value;
    fn mul(self, other: &Value) -> Value {
        Value::made_of(self.data() * other.data(), vec![(self.clone(), other.data()), (other.clone(), self.data())])
    }
}

struct Random(i64);

impl Random {
    fn between(&mut self, low: f64, high: f64) -> f64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        low + (high - low) * self.0 as f64 / (1_i64 << 31) as f64
    }
}

struct Neuron {
    weights: Vec<Value>,
    bias: Value,
}

impl Neuron {
    fn new(inputs: usize, random: &mut Random) -> Neuron {
        let weights = (0..inputs).map(|_| Value::new(random.between(-1.0, 1.0))).collect();
        Neuron { weights, bias: Value::new(random.between(-1.0, 1.0)) }
    }

    fn output(&self, inputs: &[Value]) -> Value {
        let mut total = self.bias.clone();
        for (weight, value) in self.weights.iter().zip(inputs) {
            total = &total + &(weight * value);
        }
        total.tanh()
    }
}

struct Network {
    layers: Vec<Vec<Neuron>>,
}

impl Network {
    fn new(sizes: &[usize], random: &mut Random) -> Network {
        let mut layer = |pair: &[usize]| (0..pair[1]).map(|_| Neuron::new(pair[0], random)).collect();
        Network { layers: sizes.windows(2).map(&mut layer).collect() }
    }

    fn output(&self, x: f64, y: f64) -> Value {
        let mut values = vec![Value::new(x), Value::new(y)];
        for layer in &self.layers {
            values = layer.iter().map(|neuron| neuron.output(&values)).collect();
        }
        values.swap_remove(0)
    }

    fn parameters(&self) -> Vec<&Value> {
        self.layers.iter().flatten().flat_map(|neuron| neuron.weights.iter().chain([&neuron.bias])).collect()
    }
}

fn main() {
    let mut random = Random(3);
    let mut samples = vec![];
    for _ in 0..80 {
        let (x, y) = (random.between(-1.5, 1.5), random.between(-1.5, 1.5));
        let square = x * x + y * y;
        samples.push((x, y, Value::new(if 0.4 < square && square < 1.4 { 1.0 } else { -1.0 })));
    }
    let network = Network::new(&[2, 10, 8, 1], &mut random);
    let parameters = network.parameters();
    println!("{} parameters", parameters.len());
    for epoch in 1..=200 {
        let mut loss = 0.0;
        let mut right = 0;
        let mut size = 0;
        for (x, y, wanted) in &samples {
            let output = network.output(*x, *y);
            let error = &output - wanted;
            let square = &error * &error;
            size += square.spread();
            for parameter in &parameters {
                let node = &parameter.0;
                node.data.set(node.data.get() - 0.01 * node.slope.get());
                node.slope.set(0.0);
            }
            loss += square.data();
            right += (output.data() * wanted.data() > 0.0) as i64;
        }
        if epoch % 40 == 0 {
            println!("after {epoch}: {size} values, loss {loss:.6}, {right} of {} right", samples.len());
        }
    }
    for row in -7..8 {
        let point = |column: i64| network.output(column as f64 / 10.0, row as f64 / 5.0).data();
        println!("{}", (-15..16).map(|column| if point(column) > 0.0 { '#' } else { '.' }).collect::<String>());
    }
}
