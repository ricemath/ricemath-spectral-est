step "JavaScript number form coverage and examples"
node --test wasm/tests/number_forms.mjs
tsc --strict --noEmit --target ES2022 --module NodeNext wasm/tests/number_forms_types.ts
