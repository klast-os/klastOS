// SPDX-License-Identifier: GPL-3.0-only
// Chapter 3 Lab: a 2-2-1 XOR network (forward pass,
// backpropagation & gradient descent) in plain Rust.
// Variable names match the book's equations 1-to-1.
fn sigmoid(z: f32) -> f32 { 1.0 / (1.0 + (-z).exp()) }

fn main() {
  // Four XOR cases: ([x[0], x[1]], target t)
  let data = [
    ([0.0, 0.0], 0.0), ([0.0, 1.0], 1.0),
    ([1.0, 0.0], 1.0), ([1.0, 1.0], 0.0),
  ];
  // wh/bh: input -> hidden, wo/bo: hidden -> output
  let mut wh = [[0.71_f32, -0.83], [-0.64, 0.79]];
  let mut bh = [-0.25_f32, -0.18];
  let (mut wo, mut bo) = ([1.15_f32, 1.08], -0.45_f32);
  let lr = 0.8_f32; // learning rate (step size)

  for epoch in 0..=4000 {
    let mut total_loss = 0.0;
    for &(x, t) in &data {
      // 1. FORWARD PASS: x -> z_h -> h -> z_o -> y
      let z_h = [
        wh[0][0] * x[0] + wh[0][1] * x[1] + bh[0],
        wh[1][0] * x[0] + wh[1][1] * x[1] + bh[1],
      ];
      let h = [sigmoid(z_h[0]), sigmoid(z_h[1])];
      let z_o = wo[0] * h[0] + wo[1] * h[1] + bo;
      let y = sigmoid(z_o);
      let loss = (y - t) * (y - t); // squared error
      total_loss += loss;

      // 2. BACKWARD PASS: chain rule, output -> hidden
      let dy = 2.0 * (y - t) * y * (1.0 - y);
      let dh = [
        dy * wo[0] * h[0] * (1.0 - h[0]),
        dy * wo[1] * h[1] * (1.0 - h[1]),
      ];

      // 3. GRADIENT DESCENT: w = w - lr * gradient
      for i in 0..2 {
        wo[i] -= lr * dy * h[i];
        wh[i][0] -= lr * dh[i] * x[0];
        wh[i][1] -= lr * dh[i] * x[1];
        bh[i] -= lr * dh[i];
      }
      bo -= lr * dy;
    }
    if epoch % 1000 == 0 {
      println!(
        "Epoch {epoch:4} | loss = {total_loss:.5}"
      );
    }
  }

  println!("\nTrained XOR predictions:");
  for &(x, t) in &data {
    let z_h = [
      wh[0][0] * x[0] + wh[0][1] * x[1] + bh[0],
      wh[1][0] * x[0] + wh[1][1] * x[1] + bh[1],
    ];
    let h = [sigmoid(z_h[0]), sigmoid(z_h[1])];
    let y = sigmoid(wo[0] * h[0] + wo[1] * h[1] + bo);
    println!("  {x:?} -> y = {y:.3}  (target {t})");
  }
}
