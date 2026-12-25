# Methods: complex

## Complex::new

**Calculates:** the complex number `re + i im` as a struct with the real part first.

**Equation:** `z = re + i im`. `re` and `im` have the same unit as the samples.

**Steps:** the function stores the two floats in the fields `re` and `im`. It does no check and no arithmetic. It is `const`.

**Range and errors:** every float is accepted, also NaN and infinity. There is no error.

**Source:** a definition of the structure. No outside source is needed.
