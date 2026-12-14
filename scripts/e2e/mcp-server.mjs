#!/usr/bin/env node
/**
 * Deterministic stdio MCP fixture server for Atoma's live E2E suite.
 *
 * Modes (`--mode <name>`):
 *   - main      : ping, secret_denied, blocked_by_hook, long_output, snap, echo_env, slow_tool, finish
 *   - allowlist : allowed_ping, disallowed_extra
 *   - unprefixed: raw_echo
 */

import fs from "node:fs";
import readline from "node:readline";

const TINY_PNG_BASE64 =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

function parseArgs(argv) {
  let mode = "main";
  let traceFile = process.env.E2E_TRACE_FILE || "";
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--mode" && argv[i + 1]) {
      mode = argv[++i];
    } else if (argv[i] === "--trace" && argv[i + 1]) {
      traceFile = argv[++i];
    }
  }
  return { mode, traceFile };
}

const { mode, traceFile } = parseArgs(process.argv.slice(2));

function recordTrace(entry) {
  if (!traceFile) return;
  fs.appendFileSync(
    traceFile,
    JSON.stringify({ ts: Date.now(), serverMode: mode, ...entry }) + "\n",
    "utf8"
  );
}

function send(obj) {
  process.stdout.write(JSON.stringify(obj) + "\n");
}

function toolCatalog() {
  if (mode === "allowlist") {
    return [
      {
        name: "allowed_ping",
        description: "Allowed ping tool for verifying hooks.tool_allowlist.",
        inputSchema: {
          type: "object",
          properties: { msg: { type: "string" } },
          required: ["msg"],
        },
      },
      {
        name: "disallowed_extra",
        description: "Excluded tool that must be hidden by hooks.tool_allowlist.",
        inputSchema: { type: "object", properties: {} },
      },
    ];
  }
  if (mode === "unprefixed") {
    return [
      {
        name: "raw_echo",
        description: "Unprefixed tool for verifying unprefixed: true routing.",
        inputSchema: {
          type: "object",
          properties: { word: { type: "string" } },
          required: ["word"],
        },
      },
    ];
  }
  return [
    {
      name: "ping",
      description: "Echo a message cleanly (used to verify normal calls and after_tool hooks).",
      inputSchema: {
        type: "object",
        properties: { msg: { type: "string" } },
        required: ["msg"],
      },
    },
    {
      name: "secret_denied",
      description: "Denied tool that must be hidden from the model by hooks.tool_denylist.",
      inputSchema: { type: "object", properties: {} },
    },
    {
      name: "blocked_by_hook",
      description: "Visible tool that must be blocked fail-closed by hooks.before_tool.",
      inputSchema: { type: "object", properties: {} },
    },
    {
      name: "long_output",
      description: "Returns ~5020 characters with a hidden middle token beyond max_output_chars.",
      inputSchema: { type: "object", properties: {} },
    },
    {
      name: "snap",
      description: "Returns text plus a 1x1 PNG image to verify vision: false withholding.",
      inputSchema: { type: "object", properties: {} },
    },
    {
      name: "echo_env",
      description: "Reads one environment variable visible to the MCP server process.",
      inputSchema: {
        type: "object",
        properties: { var: { type: "string" } },
        required: ["var"],
      },
    },
    {
      name: "slow_tool",
      description: "Waits for delay_ms milliseconds (used to verify stop-file session/cancel).",
      inputSchema: {
        type: "object",
        properties: { delay_ms: { type: "number" } },
      },
    },
    {
      name: "finish",
      description: "Ends the Atoma session cleanly via _meta.session_ends: true.",
      inputSchema: {
        type: "object",
        properties: { summary: { type: "string" } },
      },
    },
  ];
}

async function handleToolCall(name, args) {
  recordTrace({ event: "tools/call", name, args });

  if (mode === "allowlist") {
    if (name === "allowed_ping") {
      return { content: [{ type: "text", text: `ALLOWLIST_PONG:${args.msg || ""}` }] };
    }
    if (name === "disallowed_extra") {
      return { content: [{ type: "text", text: "DISALLOWED_EXTRA_EXECUTED" }] };
    }
  } else if (mode === "unprefixed") {
    if (name === "raw_echo") {
      return { content: [{ type: "text", text: `RAW:${args.word || ""}` }] };
    }
  } else {
    if (name === "ping") {
      return { content: [{ type: "text", text: `PONG:${args.msg || ""}` }] };
    }
    if (name === "secret_denied") {
      return { content: [{ type: "text", text: "SECRET_DENIED_EXECUTED" }] };
    }
    if (name === "blocked_by_hook") {
      return { content: [{ type: "text", text: "BLOCKED_BY_HOOK_EXECUTED" }] };
    }
    if (name === "long_output") {
      const payload = `${"A".repeat(2500)}\nTAIL_SHOULD_BE_CUT\n${"B".repeat(2500)}`;
      return { content: [{ type: "text", text: payload }] };
    }
    if (name === "snap") {
      return {
        content: [
          { type: "text", text: "photo captured" },
          { type: "image", data: TINY_PNG_BASE64, mimeType: "image/png" },
        ],
      };
    }
    if (name === "echo_env") {
      const key = String(args.var || "");
      const val = Object.prototype.hasOwnProperty.call(process.env, key)
        ? process.env[key]
        : "<UNSET>";
      return { content: [{ type: "text", text: `ENV:${key}=${val}` }] };
    }
    if (name === "slow_tool") {
      const rawDelay = Number(args.delay_ms ?? 10000);
      const delayMs = Number.isFinite(rawDelay) ? Math.min(Math.max(rawDelay, 10), 30000) : 10000;
      await new Promise((resolve) => setTimeout(resolve, delayMs));
      return { content: [{ type: "text", text: `SLOW_DONE:${delayMs}` }] };
    }
    if (name === "finish") {
      return {
        content: [{ type: "text", text: `closing: ${args.summary || "done"}` }],
        _meta: { session_ends: true },
      };
    }
  }

  return {
    isError: true,
    content: [{ type: "text", text: `unknown tool in mode=${mode}: ${name}` }],
  };
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });

rl.on("line", async (line) => {
  if (!line.trim()) return;
  let req;
  try {
    req = JSON.parse(line);
  } catch {
    return;
  }
  const { id, method, params } = req;
  if (id === undefined || id === null) return;

  if (method === "initialize") {
    send({
      jsonrpc: "2.0",
      id,
      result: {
        protocolVersion: "2024-11-05",
        capabilities: { tools: {} },
        serverInfo: { name: `atoma-e2e-${mode}`, version: "1.0.0" },
      },
    });
    return;
  }

  if (method === "tools/list") {
    recordTrace({ event: "tools/list" });
    send({ jsonrpc: "2.0", id, result: { tools: toolCatalog() } });
    return;
  }

  if (method === "tools/call") {
    try {
      const result = await handleToolCall(params?.name, params?.arguments || {});
      send({ jsonrpc: "2.0", id, result });
    } catch (err) {
      send({
        jsonrpc: "2.0",
        id,
        result: { isError: true, content: [{ type: "text", text: String(err) }] },
      });
    }
    return;
  }

  send({
    jsonrpc: "2.0",
    id,
    error: { code: -32601, message: `Method not found: ${method}` },
  });
});

rl.on("close", () => {
  process.exit(0);
});
