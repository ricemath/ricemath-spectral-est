# Execute the Python blocks of the task guides; cargo test runs their Rust blocks.
step "task guides: Python examples and wrong-result rejection"
python3 -I tools/document_examples.py --self-test
