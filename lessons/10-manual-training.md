# 10. Learn a line in plain Rust

**Builds on:** [the mean and memorizer](09-what-models-learn.md). A mean
ignores the input; a memorizer doesn't make use of relationships between
different inputs. Let's fit a rule that can predict at new values of `x`.
We'll use five clean `(x, y)` examples before returning to sensor CSVs.

| `x` (input) | -2 | -1 | 0 | 1 | 2 |
|---|---:|---:|---:|---:|---:|
| `y` (known answer) | -3 | -1 | 1 | 3 | 5 |

The model is `prediction = weight * x + bias`. The **weight** is how much
the prediction increases when `x` increases by one. The **bias** is the
prediction at `x=0`. These two fitted numbers are the **parameters**. The
data follow `y = 2*x + 1` but we don't put `2` or `1` into the trainer.

## Find the downhill direction without calculus

Imagine turning the weight knob a little and watching MSE. The **slope**
or derivative tells us how fast MSE changes per unit turn *right here*.
A positive slope means a small increase makes loss worse; a negative
slope means it helps. With two knobs, hold the other fixed while finding
each slope. The list `[slope_for_weight, slope_for_bias]` is the **gradient**.

For one row the error is `e = w*x+b-y`. If we add a small `d` to the
weight, the error is `e + d*x`. Expand its square:

```text
(e + d*x)^2 - e^2 = 2*e*d*x + (d*x)^2
change in squared error per unit d = 2*e*x + d*x*x
```

As `d` gets tiny the last term vanishes. So the weight slope is `2*e*x`
for that row. Adding `d` to the bias changes `e` by `d`, so the bias slope
is `2*e`. Since MSE averages rows' squares, average their slopes too.
For example, at zero parameters the row `x=2, y=5` has `e=-5`, giving
squared error `25`, weight slope `-20`, and bias slope `-10` before averaging.

**Gradient descent** repeatedly subtracts `learning_rate * slope` from
each parameter. Both slopes must be computed at the same old parameters.
The **learning rate** is the step-size multiplier: we choose it, and we
choose the number of updates. Such choices are **hyperparameters**, not
learned parameters. A slope suggests a direction locally; a large step
can overshoot and increase loss.

**Lab.** In your existing `sensor-ai` package add `pub mod manual;` and
implement `Line` with `predict`, `loss_and_gradient`, and a mutating
`update`. Add `examples/manual_line.rs`. `fold`'s tuple carries the three
sums without allocating; `&mut self` lets the update change the parameters.
This lab needs no tensor library.

**Reference.** [Training math](../crates/sensor-ai/src/manual.rs)
and [manual_line.rs](../crates/sensor-ai/examples/manual_line.rs):
`cargo run --locked -p sensor-ai --example manual_line`.

**Exercise.** Predict whether increasing `w` slightly at zero helps. To
check, evaluate MSE at `w=+1e-5` and `w=-1e-5` with `b=0`, subtract those
losses, and divide by `2e-5` (the distance between the two weights). This
**finite difference** estimates the slope independently of your gradient
code. Start at `(0,0)` and run 60 updates with rate `0.1`. Then change just
the rate to `0.6`; explain the instability, and restore the original rate.

<details>
<summary>Worked check</summary>

Initial MSE is `9`, and the two derivatives are `-8` and `-2`. The first
update gives `(0.8, 0.2)`. The inputs average to zero and their squares
average to two, so averaging `2*e*x` gives `4*(w-2)`: the bias contribution
cancels. Each update therefore multiplies the weight's distance *with sign*
from `2` by `1-4*rate`, or `-1.4` at rate `0.6`. The error flips sign
and grows. At `0.1`, both parameters converge and the prediction at `x=3`
is about `7`. The numerical gradient check verifies a slope; it isn't
the algorithm used to fit this model.

</details>

[Next: split and scale](11-preprocessing.md) · [Course map](../CURRICULUM.md)
