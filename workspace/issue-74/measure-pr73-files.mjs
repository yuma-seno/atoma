const repo = "yuma-seno/atoma";
let page = 1, all = [];
for (;;) {
  const r = await fetch(`https://api.github.com/repos/${repo}/pulls/73/files?per_page=100&page=${page}`);
  if (!r.ok) { console.log("HTTP", r.status, "on page", page); break; }
  const j = await r.json();
  if (!Array.isArray(j) || j.length === 0) break;
  all = all.concat(j); page++;
  if (page > 6) break;
}
let sumAdd = 0, sumDel = 0, withPatch = 0, withoutPatch = 0, textIns = 0, textDel = 0;
let patchlessMax = null;
for (const f of all) {
  sumAdd += f.additions || 0; sumDel += f.deletions || 0;
  if (f.patch) {
    withPatch++;
    for (const l of f.patch.split("\n")) {
      if (l.startsWith("+") && !l.startsWith("+++")) textIns++;
      if (l.startsWith("-") && !l.startsWith("---")) textDel++;
    }
  } else {
    withoutPatch++;
    const n = (f.additions || 0) + (f.deletions || 0);
    if (!patchlessMax || n > patchlessMax.n) patchlessMax = { n, f: f.filename, a: f.additions, d: f.deletions };
  }
}
console.log("entries:", all.length, "withPatch:", withPatch, "patchless:", withoutPatch);
console.log("sum additions:", sumAdd, "sum deletions:", sumDel);
console.log("patch-text +/-:", textIns, textDel);
console.log("largest patchless:", JSON.stringify(patchlessMax));
