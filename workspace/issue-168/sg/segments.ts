function segmentsOf(text) {
  const chars = [...text];
  const original = [...text];
  let quote = null;
  let openAt = -1;
  const DOUBLE_ESCAPABLE = new Set(["$", "`", `"`, "\\", "\n"]);
  for (let index = 0; index < chars.length; index += 1) {
    const char = chars[index];
    if (quote === null) {
      if (char === `"` || char === `'`) {
        quote = char;
        openAt = index;
      } else if (char === "\\") {
        index += 1;
      }
      continue;
    }
    if (quote === `'`) {
      if (char === `'`) {
        quote = null;
      } else if (char === "|" || char === ";" || char === "&" || char === "\n") {
        chars[index] = " ";
      }
      continue;
    }
    if (char === `"`) {
      quote = null;
      continue;
    }
    if (char === "\\" && DOUBLE_ESCAPABLE.has(chars[index + 1] ?? "")) {
      index += 1;
      continue;
    }
    if (char === "|" || char === ";" || char === "&" || char === "\n")
      chars[index] = " ";
  }
  if (quote !== null) {
    for (let index = openAt; index < chars.length; index += 1)
      chars[index] = original[index];
  }
  return chars.join("").split(/\s*(?:&&|\|\||[;|&\n])\s*/);
}
