# The examples of docs/guide/numbers-with-an-uncertainty.md give the output that the page shows.
step "guide: numbers with an uncertainty"
guide_dir=target/guide
mkdir -p "$guide_dir"
cargo run --offline --locked $J --quiet --example uncertainty_guide > "$guide_dir/rust.txt"
(cd examples/go && go run .) > "$guide_dir/go.txt"
python3 -I tools/check_guide.py docs/guide/numbers-with-an-uncertainty.md "$guide_dir/rust.txt" "$guide_dir/go.txt"
