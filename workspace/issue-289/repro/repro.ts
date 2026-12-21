// Mirrors executeShell's spawn + timeout + Promise.all drain (shell.ts:18034-18068).
const KILL_GRACE_MS = 5000;
const cmd = process.argv[2];
const timeoutS = Number(process.argv[3] ?? 2);
const t0 = Date.now();
const child = Bun.spawn(["bash", "-lc", cmd], { cwd: "/tmp", env: { ...process.env }, stdin: "ignore", stdout: "pipe", stderr: "pipe", detached: true });
let stoppedBy: string | undefined;
const timer = setTimeout(() => {
  stoppedBy = "SIGTERM";
  try { process.kill(-child.pid, "SIGTERM"); } catch {}
  setTimeout(() => { stoppedBy = "SIGKILL"; try { process.kill(-child.pid, "SIGKILL"); } catch {} }, KILL_GRACE_MS);
}, timeoutS * 1000);
const exited = await child.exited;
console.log(`child.exited at ${Date.now() - t0}ms exit=${exited} stoppedBy=${stoppedBy}`);
await Promise.race([
  Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text()]).then(() => "drained"),
  new Promise((r) => setTimeout(() => r("STILL WAITING after 15s"), 15000)),
]).then((s) => console.log(`pipes: ${s} at ${Date.now() - t0}ms`));
clearTimeout(timer);
process.exit(0);
