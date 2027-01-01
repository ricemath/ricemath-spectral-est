# Batch calls

Each call applies its scalar function in input order. It uses the same arithmetic.
The input and result slices have the same length. A length error changes no output.
An invalid element gets NaN. Later elements are still calculated.
The result gives the first failed index and its scalar error.
The walk parameters are constant for a table. No storage is allocated.

## drw_covariance_batch

Apply `drw_covariance` to each lag. Its formula, units and range rules are unchanged.
See [the scalar method](drw.md#drw_covariance).

## drw_structure_function_batch

Apply `drw_structure_function` to each lag. Its formula, units and range rules are unchanged.
See [the scalar method](drw.md#drw_structure_function).

## drw_power_batch

Apply `drw_power` to each frequency. Its formula, units and range rules are unchanged.
See [the scalar method](drw.md#drw_power).
