cd /home/runner/work/atoma/atoma
cp src/infra/acp.rs /tmp/acp.good.rs
python3 - <<'PY'
p='src/infra/acp.rs'
s=open(p).read()
s=s.replace('.mcp_servers(mcp_servers.clone())\n                .system_prompt(system_prompt.clone())\n                .meta(meta.clone());','.mcp_servers(mcp_servers.clone());')
open(p,'w').write(s)
PY
cargo test --locked --lib infra::acp::tests::resume > /tmp/atomaton-workspace/mutant.log 2>&1
cp /tmp/acp.good.rs src/infra/acp.rs
echo DONE >> /tmp/atomaton-workspace/mutant.log
