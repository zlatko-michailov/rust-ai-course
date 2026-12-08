use candle_core::{Device, Tensor, Var};
use candle_nn::{Optimizer, SGD, loss};
use sensor_ai::manual::{LINE, Line};

fn main() -> candle_core::Result<()> {
    let device = Device::Cpu;
    let input = Tensor::new(&LINE.map(|(x, _)| x as f32), &device)?;
    let target = Tensor::new(&LINE.map(|(_, y)| y as f32), &device)?;
    let weight = Var::new(0f32, &device)?;
    let bias = Var::new(0f32, &device)?;
    let weight_t = weight.as_tensor();
    let bias_t = bias.as_tensor();
    let objective = || {
        loss::mse(
            &input.broadcast_mul(weight_t)?.broadcast_add(bias_t)?,
            &target,
        )
    };
    let initial = objective()?;
    let gradients = initial.backward()?;
    let (_, manual) = Line::default().loss_and_gradient();
    for (param, expected) in [(weight_t, manual[0]), (bias_t, manual[1])] {
        let observed = gradients
            .get(param)
            .expect("parameter participates in the loss")
            .to_scalar::<f32>()?;
        println!("Candle gradient={observed:.1}, manual={expected:.1}");
        assert!((f64::from(observed) - expected).abs() < 1e-5);
    }
    let mut optimizer = SGD::new(vec![weight.clone(), bias.clone()], 0.1)?;
    for _ in 0..60 {
        optimizer.backward_step(&objective()?)?;
    }
    println!(
        "weight={:.6}, bias={:.6}, MSE={:.3e}",
        weight.to_scalar::<f32>()?,
        bias.to_scalar::<f32>()?,
        objective()?.to_scalar::<f32>()?
    );
    Ok(())
}
