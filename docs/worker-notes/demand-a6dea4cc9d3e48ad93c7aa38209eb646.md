Plan: pin libm =0.2.16, add tests/plain_api.rs (+tsv), edge_inputs.rs, properties.rs, api_names.rs, docs/validation-gaps.tsv, changelog part.
- Start: reading API surface (lib.rs exports, cross, drw, lightcurve modules).
- plain_api.rs + tsv written (68 calls, no Err); libm pinned. Next: edge_inputs, properties, api_names, gaps, changelog.
- edge_inputs.rs written; fixed NaN->Overflow in src/drw.rs and src/lightcurve.rs. Next: properties, api_names, gaps, changelog, go/ada check.
- properties, api_names, gaps, changelog, go drw fix done; running full tests, then go lightcurve fix.
