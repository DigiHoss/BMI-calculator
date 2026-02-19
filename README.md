# bmi_calculator

A small command-line BMI calculator written in Rust.

Summary

- Calculates body mass index (BMI) from user-entered weight (kg) and height (m).
- Classifies BMI into categories: Underweight, Normal, Obesity.

Features

- Simple CLI input prompts.
- Input validation for numeric values and non-zero height.
- Clear formatted output with BMI to 2 decimal places.

Build

Requires Rust toolchain (rustc and cargo). If you don't have Rust installed, follow the instructions at https://www.rust-lang.org/tools/install.

From the project root:

```powershell
cargo build --release
```

Run

```powershell
cargo run --release
```

Example

- Enter height: 1.75
- Enter weight: 68
- Output: Your BMI is : 22.20\nBMI Category is Normal

Notes / Next steps

- Add unit tests for BMI calculation and classification.
- Add CLI argument support to allow non-interactive usage (e.g., `--height 1.75 --weight 68`).

License

This project is available under the MIT License — see LICENSE for details. Replace the author/year information in LICENSE as needed.
