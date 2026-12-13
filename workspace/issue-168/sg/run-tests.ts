const { main } = require("./shell-guard.ts");
const cases = [
  ["repro pattern", JSON.stringify("cd /tmp/atomaton-workspace/fetch && grep -n -i \"PostToolUse\\|tool_response\\|toolResult\\|tool_output\\|non-interactive\\|codex exec\\|headless\" file.txt"), true],
  ["grep curl|fetch", JSON.stringify("grep -E \"curl|fetch\" file.txt"), true],
  ["quoted semicolon", JSON.stringify("grep \"a;b\" file.txt"), true],
  ["quoted pipe in sed", JSON.stringify("grep -n \"tool_response\\|tool_output\" developers.txt"), true],
  ["real agy invocation", JSON.stringify("agy --version"), false],
  ["real curl after pipe", JSON.stringify("echo hi && curl http://x"), false],
  ["sh -c inner codex", JSON.stringify("sh -c \"codex exec --foo\""), false],
  ["git commit", JSON.stringify("git commit -m x"), false],
  ["substitution curl", JSON.stringify("grep \"$(curl http://x)\" file.txt"), false],
  ["escaped double quote in pattern", JSON.stringify("grep \"say \\\"codex\\\" now\" file.txt"), true],
  ["quoted newlines", JSON.stringify("grep \"line1|line2\" file.txt"), true],
];
const origLog = console.log;
let failures = 0;
for (const [name, cmd, expectAllow] of cases) {
  const buf = [];
  console.log = (...a) => buf.push(a.join(" "));
  await main("agent");
  console.log = origLog;
  const out = JSON.parse(buf[0]);
  const ok = out.allow === expectAllow;
  if (!ok) failures++;
  console.error(`${ok ? "PASS" : "FAIL"} ${name}: allow=${out.allow} expected=${expectAllow} ${out.reason ? "reason=" + out.reason.slice(0, 90) : ""}`);
}
console.error(failures === 0 ? "ALL PASS" : `${failures} FAILURES`);
