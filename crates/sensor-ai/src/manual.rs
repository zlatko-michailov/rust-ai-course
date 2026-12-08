pub const LINE: [(f64, f64); 5] = [(-2., -3.), (-1., -1.), (0., 1.), (1., 3.), (2., 5.)];

#[derive(Debug, Default, Clone, Copy)]
pub struct Line {
    pub weight: f64,
    pub bias: f64,
}

impl Line {
    pub fn predict(self, x: f64) -> f64 {
        self.weight * x + self.bias
    }

    pub fn loss_and_gradient(self) -> (f64, [f64; 2]) {
        let (loss, dw, db) = LINE.iter().fold((0., 0., 0.), |(loss, dw, db), &(x, y)| {
            let error = self.predict(x) - y;
            (loss + error * error, dw + 2. * error * x, db + 2. * error)
        });
        let n = LINE.len() as f64;
        (loss / n, [dw / n, db / n])
    }

    pub fn update(&mut self, rate: f64) {
        let (_, [dw, db]) = self.loss_and_gradient();
        self.weight -= rate * dw;
        self.bias -= rate * db;
    }
}
