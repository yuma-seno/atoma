cd /home/runner/work/atoma/atoma
cargo fmt -- --check src/infra/acp.rs > /tmp/atomaton-workspace/fmt2.log 2>&1; echo "FMT=$?" >> /tmp/atomaton-workspace/final.log
cargo test --locked --lib infra::acp > /tmp/atomaton-workspace/final-test.log 2>&1; echo "TEST=$?" >> /tmp/atomaton-workspace/final.log
cargo clippy --locked --lib --tests > /tmp/atomaton-workspace/clippy.log 2>&1; echo "CLIPPY=$?" >> /tmp/atomaton-workspace/final.log
