const repo = "yuma-seno/atoma";
const pr = await (await fetch(`https://api.github.com/repos/${repo}/pulls/73`)).json();
console.log("PR object: additions", pr.additions, "deletions", pr.deletions, "changed_files", pr.changed_files);
let page = 1, all = [];
for (;;) {
  const r = await fetch(`https://api.github.com/repos/${repo}/pulls/73/files?per_page=100&page=${page}`);
  const j = await r.json();
  if (!Array.isArray(j) || j.length === 0) break;
  all = all.concat(j); page++;
}
let cum = 0, lastRendered = null, firstPatchless = null, outOfOrder = 0, seenPatchless = false;
for (const f of all) {
  const has = !!f.patch;
  if (has) {
    if (seenPatchless) outOfOrder++;
    cum += (f.additions||0) + (f.deletions||0);
    lastRendered = f.filename;
  } else {
    if (!firstPatchless) firstPatchless = f.filename;
    seenPatchless = true;
  }
}
console.log("entries:", all.length, "| last rendered:", lastRendered, "| cumulative rendered +/-:", cum);
console.log("first patchless:", firstPatchless, "| rendered-after-patchless (order violations):", outOfOrder);
const fieldsAbsent = all.filter(f => !f.patch && f.additions === undefined && f.deletions === undefined).length;
const zeroCounted = all.filter(f => !f.patch && f.additions === 0 && f.deletions === 0).length;
console.log("patchless with absent counts:", fieldsAbsent, "| patchless with 0/0:", zeroCounted);
