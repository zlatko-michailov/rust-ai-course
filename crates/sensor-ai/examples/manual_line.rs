use sensor_ai::manual::Line;

fn main() {
    let mut line = Line::default();
    let (loss, gradient) = line.loss_and_gradient();
    let epsilon = 1e-5;
    let plus = Line {
        weight: epsilon,
        ..line
    }
    .loss_and_gradient()
    .0;
    let minus = Line {
        weight: -epsilon,
        ..line
    }
    .loss_and_gradient()
    .0;
    let numerical_dw = (plus - minus) / (2. * epsilon);
    println!(
        "initial MSE={loss:.1}, dMSE/dw={:.1} (numerical {numerical_dw:.1}), dMSE/db={:.1}",
        gradient[0], gradient[1]
    );
    for _ in 0..60 {
        line.update(0.1);
    }
    println!(
        "weight={:.6}, bias={:.6}, prediction at 3={:.6}",
        line.weight,
        line.bias,
        line.predict(3.)
    );
}
