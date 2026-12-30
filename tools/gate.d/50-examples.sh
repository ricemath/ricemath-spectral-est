# The examples of docs/pages/examples.md give the output that the page shows.
step "examples from daily work"
examples_dir=target/examples-page
mkdir -p "$examples_dir"
cargo run --offline --locked $J --quiet --example daily_examples > "$examples_dir/rust.txt"
python3 -I tools/check_examples.py docs/pages/examples.md "$examples_dir/rust.txt"
