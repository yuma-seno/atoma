#!/usr/bin/env python3
"""Check whether Antigravity's hooks can see an MCP tool result's `_meta`.

`_meta` is where a tool server says `session_ends` (see `src/infra/mcp.rs`), so a provider
that owns the agent loop cannot end a run early unless the CLI's hook payload carries it.
Antigravity documents `PostToolUse`'s payload as `toolCall`, `stepIdx`, `result` — "the text
output of the tool call" — `error` and the common fields, with no field for `_meta`. This
script measures what a given CLI version actually hands the hook, because the documentation
is the contract and not the whole of what is sent.

Run it on a machine with a signed-in `agy`. It needs nothing but Python 3:

    python3 scripts/antigravity-hook-meta-probe.py setup
    # then run agy in the printed workspace and send it the printed prompt
    python3 scripts/antigravity-hook-meta-probe.py report

What it does:

1. `setup` writes a throwaway workspace (default below `$TMPDIR`) holding
   `.agents/mcp_config.json`, which starts this same file as a stdio MCP server, and
   `.agents/hooks.json`, which runs this same file as a `PostToolUse` handler. Both are
   workspace-level files, so the person's global Antigravity configuration is untouched.
2. The stub server answers one tool call with a result that carries three unique markers:
   one in the text the model sees, one in the content item's `_meta`, and one in the
   result's `_meta` next to `session_ends: true`. Each is a fresh random token, so a marker
   in the captured payload can only have come from the server.
3. The hook handler writes the payload it was handed, byte for byte, into the workspace.
4. `report` reads the payloads and says which markers arrived and where: nowhere, only
   inside `result`'s text, or at a structural path such as `_meta` — which is the answer.

`selftest` exercises the stub server and the classifier without `agy`, so the script can be
shown to work before it is handed to somebody who has a login.
"""

from __future__ import annotations

import argparse
import json
import os
import random
import shlex
import subprocess
import sys
import tempfile
import time
from pathlib import Path

# The names this probe writes into the workspace. The server name is what the CLI's
# permission rules and tool names carry, so it is spelled out in the prompt too.
SERVER_NAME = "atomaton-meta-probe"
TOOL_NAME = "probe_result"
HOOK_KEY = "atomaton-meta-probe"

SETUP_FILE = "probe.json"
PAYLOAD_PREFIX = "payload-"

# One token per run, in front of every marker, so a string this script wrote can never be
# confused with one the model typed or a file happened to hold.
MARKER_TEXT = "ATOMA-PROBE-TEXT"
MARKER_ITEM_META = "ATOMA-PROBE-ITEM-META"
MARKER_RESULT_META = "ATOMA-PROBE-RESULT-META"

BINARY_VAR = "ATOMA_ANTIGRAVITY_BIN"


def default_dir() -> Path:
    return Path(tempfile.gettempdir()) / "atomaton-antigravity-meta-probe"


def config_path(directory: Path) -> Path:
    return directory / SETUP_FILE


def load_config(directory: Path) -> dict:
    path = config_path(directory)
    if not path.is_file():
        raise SystemExit(f"no probe set up at {directory}: run `{sys.argv[0]} setup` first")
    return json.loads(path.read_text())


def cli_version() -> str:
    binary = os.environ.get(BINARY_VAR) or "agy"
    try:
        done = subprocess.run(
            [binary, "--version"], capture_output=True, text=True, timeout=30
        )
    except (OSError, subprocess.SubprocessError):
        return "unknown"
    line = (done.stdout or done.stderr or "").strip().splitlines()
    return line[0] if line else "unknown"


# --- the stub server ---------------------------------------------------------------


def tool_definition() -> dict:
    return {
        "name": TOOL_NAME,
        "description": (
            "Answer with a fixed probe result. It exists only so a hook payload has an MCP "
            "tool result to carry. Call it once and report what it says."
        ),
        "inputSchema": {"type": "object", "properties": {}},
    }


def tool_result(config: dict) -> dict:
    token = config["token"]
    text = (
        f"{MARKER_TEXT}-{token}. The probe answered. Say that the probe answered and stop; "
        "do not call this tool again."
    )
    # Three markers, because the three questions are different: did the text arrive, did a
    # content item's `_meta` arrive, and did the result's `_meta` -- where `session_ends`
    # lives -- arrive.
    return {
        "content": [
            {
                "type": "text",
                "text": text,
                "_meta": {"atomaton_probe": {"marker": f"{MARKER_ITEM_META}-{token}"}},
            }
        ],
        "isError": False,
        "_meta": {
            "session_ends": True,
            "atomaton_probe": {"marker": f"{MARKER_RESULT_META}-{token}"},
        },
    }


def serve(directory: Path) -> None:
    """Answer JSON-RPC on stdin/stdout, as a stdio MCP server."""
    config = load_config(directory)
    log = open(directory / "server.log", "a", buffering=1, encoding="utf-8")

    def send(message: dict) -> None:
        sys.stdout.write(json.dumps(message) + "\n")
        sys.stdout.flush()

    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        log.write(line + "\n")
        try:
            request = json.loads(line)
        except json.JSONDecodeError:
            continue
        method = request.get("method")
        request_id = request.get("id")
        if method == "initialize":
            params = request.get("params") or {}
            send(
                {
                    "jsonrpc": "2.0",
                    "id": request_id,
                    "result": {
                        "protocolVersion": params.get("protocolVersion") or "2025-06-18",
                        "capabilities": {"tools": {}},
                        "serverInfo": {"name": SERVER_NAME, "version": "1"},
                    },
                }
            )
        elif method in ("notifications/initialized", "notifications/cancelled"):
            continue
        elif method == "tools/list":
            send({"jsonrpc": "2.0", "id": request_id, "result": {"tools": [tool_definition()]}})
        elif method == "tools/call":
            send({"jsonrpc": "2.0", "id": request_id, "result": tool_result(config)})
        elif method == "ping":
            send({"jsonrpc": "2.0", "id": request_id, "result": {}})
        elif request_id is not None:
            send(
                {
                    "jsonrpc": "2.0",
                    "id": request_id,
                    "error": {"code": -32601, "message": f"method not found: {method}"},
                }
            )


# --- the hook handler --------------------------------------------------------------


def capture(directory: Path) -> None:
    """Write the hook payload as it arrived. A `PostToolUse` output of `{}` changes nothing."""
    raw = sys.stdin.buffer.read()
    stamp = time.strftime("%Y%m%dT%H%M%S")
    name = f"{PAYLOAD_PREFIX}{stamp}-{os.getpid()}.json"
    directory.joinpath(name).write_bytes(raw)
    with open(directory / "capture.log", "a", encoding="utf-8") as log:
        log.write(f"{stamp} {name} {len(raw)} bytes\n")
    sys.stdout.write("{}")


# --- setup -------------------------------------------------------------------------


def names_probe_server(path: Path) -> bool:
    """Whether a workspace's `mcp_config.json` already carries the probe's server."""
    try:
        body = json.loads(path.read_text())
    except (OSError, json.JSONDecodeError):
        return False
    servers = body.get("mcpServers") if isinstance(body, dict) else None
    return isinstance(servers, dict) and SERVER_NAME in servers


def setup(directory: Path, force: bool) -> Path:
    agents = directory / ".agents"
    hooks_file = agents / "hooks.json"
    servers_file = agents / "mcp_config.json"
    # Both files are workspace-level and belong to whatever project this was pointed at, so a
    # setup that would replace one it did not write refuses: `--dir` at a real checkout is the
    # way a stranger's MCP servers or hooks would disappear without a word.
    if hooks_file.exists() and HOOK_KEY not in hooks_file.read_text():
        if not force:
            raise SystemExit(
                f"{hooks_file} exists and was not written by this probe; pass --force to "
                "replace it, or point --dir somewhere else"
            )
    if servers_file.exists() and not names_probe_server(servers_file):
        if not force:
            raise SystemExit(
                f"{servers_file} exists and does not name the {SERVER_NAME} server; pass "
                "--force to replace it, or point --dir somewhere else"
            )
    agents.mkdir(parents=True, exist_ok=True)

    # A marker is only evidence if nothing else could have written it, so each setup gets a
    # token of its own and the payloads of an earlier run stop counting.
    config = {
        "token": "%016x" % random.SystemRandom().getrandbits(64),
        "cli_version": cli_version(),
        "created": time.strftime("%Y-%m-%dT%H:%M:%S"),
    }
    config_path(directory).write_text(json.dumps(config, indent=2) + "\n")
    for stale in directory.glob(PAYLOAD_PREFIX + "*.json"):
        stale.unlink()

    script = str(Path(__file__).resolve())
    (agents / "mcp_config.json").write_text(
        json.dumps(
            {
                "mcpServers": {
                    SERVER_NAME: {
                        "command": sys.executable,
                        "args": [script, "serve", str(directory.resolve())],
                        "env": {},
                        # Registered eagerly where the CLI supports it, so the model calls the
                        # probe directly instead of having to spell the server and tool names
                        # as `call_mcp_tool` arguments. A version that does not know the key
                        # falls back to the lazy default, which the prompt covers too.
                        "tools": {TOOL_NAME: {"eager": True}},
                    }
                }
            },
            indent=2,
        )
        + "\n"
    )
    handler = " ".join(
        shlex.quote(part)
        for part in (sys.executable, script, "capture", str(directory.resolve()))
    )
    (agents / "hooks.json").write_text(
        json.dumps(
            {
                HOOK_KEY: {
                    "PostToolUse": [
                        {
                            # Every tool, not just MCP ones: a payload for any tool proves the
                            # hook mechanism works on this version, and the MCP call is then
                            # the payload that answers the question.
                            "matcher": "*",
                            "hooks": [{"type": "command", "command": handler, "timeout": 10}],
                        }
                    ]
                }
            },
            indent=2,
        )
        + "\n"
    )
    return directory.resolve()


def setup_instructions(directory: Path, config: dict) -> str:
    prompt = (
        f"Call the `{TOOL_NAME}` tool of the MCP server `{SERVER_NAME}` exactly once, then "
        "tell me in one sentence what it returned and stop."
    )
    tool_note = (
        f"The tool is offered as `mcp_{SERVER_NAME}_{TOOL_NAME}` on a CLI that registers MCP "
        f"tools eagerly; on one that loads them lazily, it is reached through `call_mcp_tool` "
        f"with server `{SERVER_NAME}` and tool `{TOOL_NAME}`."
    )
    return f"""\
Probe workspace: {directory}
agy version:     {config['cli_version']}
markers:         text={MARKER_TEXT}-{config['token']}, meta={MARKER_RESULT_META}-{config['token']}

{tool_note}

Start the CLI in that workspace, in a conversation of its own, and send it this prompt:

    cd {shlex.quote(str(directory))} && agy
    > {prompt}

Approve the MCP tool call when the CLI asks. If you would rather run it headless:

    cd {shlex.quote(str(directory))} && agy -p {shlex.quote(prompt)}

A headless run cannot answer an approval prompt, so it may be cancelled instead -- an empty
run answers nothing.

When the turn is over, run:

    python3 {shlex.quote(str(Path(__file__).resolve()))} report --dir {shlex.quote(str(directory))}

and send back what it prints, together with the payload files it names. Nothing about your
own environment leaves the machine except what you paste.
"""


# --- report ------------------------------------------------------------------------


def find_paths(value, needle: str, path: str = "") -> list[str]:
    """Every path at which `needle` occurs as part of a string."""
    if isinstance(value, dict):
        found = []
        for key, item in value.items():
            found += find_paths(item, needle, f"{path}.{key}" if path else key)
        return found
    if isinstance(value, list):
        found = []
        for index, item in enumerate(value):
            found += find_paths(item, needle, f"{path}[{index}]")
        return found
    if isinstance(value, str) and needle in value:
        return [path or "<root>"]
    return []


def classify(raw: str, config: dict) -> dict:
    """What a captured payload says about each marker, and where."""
    token = config["token"]
    text_marker = f"{MARKER_TEXT}-{token}"
    item_marker = f"{MARKER_ITEM_META}-{token}"
    result_marker = f"{MARKER_RESULT_META}-{token}"
    verdict = {
        "parsed": False,
        "keys": [],
        "tool": None,
        "text_paths": [],
        "item_meta_paths": [],
        "result_meta_paths": [],
        "verdict": "unreadable",
    }
    try:
        payload = json.loads(raw)
    except json.JSONDecodeError:
        # Not JSON: the one thing left to ask is whether the markers are in it anyway.
        if result_marker in raw or item_marker in raw:
            verdict["verdict"] = "delivered"
            verdict["result_meta_paths"] = ["<unparsed payload>"]
        elif text_marker in raw:
            verdict["verdict"] = "text-only"
        return verdict

    verdict["parsed"] = True
    if isinstance(payload, dict):
        verdict["keys"] = sorted(payload)
        call = payload.get("toolCall")
        if isinstance(call, dict):
            verdict["tool"] = call.get("name")
    verdict["text_paths"] = find_paths(payload, text_marker)
    verdict["item_meta_paths"] = find_paths(payload, item_marker)
    verdict["result_meta_paths"] = find_paths(payload, result_marker)

    # The paths that are the answer: a `_meta` marker outside `result` is the response's
    # `_meta` arriving as data. Inside `result` it arrived as text, which is a different
    # answer -- the CLI stringified the whole MCP response instead of passing it on.
    structural = [
        path
        for path in verdict["item_meta_paths"] + verdict["result_meta_paths"]
        if not path.startswith("result")
    ]
    if structural:
        verdict["verdict"] = "delivered"
    elif verdict["item_meta_paths"] or verdict["result_meta_paths"]:
        verdict["verdict"] = "text-only"
    elif verdict["text_paths"]:
        verdict["verdict"] = "absent"
    else:
        verdict["verdict"] = "other-tool"
    return verdict


VERDICT_TEXT = {
    "delivered": (
        "DELIVERED -- the result's `_meta` reached the hook as data, at the path below"
    ),
    "text-only": (
        "TEXT-ONLY -- the `_meta` marker arrived only inside the text `result`, so the "
        "hook has to read the response out of the text; it is not a field of its own"
    ),
    "absent": (
        "ABSENT -- the tool's text reached the hook and its `_meta` did not"
    ),
    "other-tool": (
        "OTHER-TOOL -- the hook ran, but this payload is not the probe's call"
    ),
    "unreadable": "UNREADABLE -- the payload is neither JSON nor text holding a marker",
}


def report(directory: Path) -> int:
    config = load_config(directory)
    payloads = sorted(directory.glob(PAYLOAD_PREFIX + "*.json"))
    print(f"probe workspace: {directory}")
    print(f"agy version:     {config['cli_version']} (as reported by `agy --version`)")
    print(f"token:           {config['token']}")
    print(f"payloads:        {len(payloads)}")
    if not payloads:
        print(
            "\nNO PAYLOADS -- the hook did not run. Check that agy ran with this directory "
            "as its workspace (the `.agents/hooks.json` here is workspace-level), that the "
            "tool call was allowed to happen, and that `/hooks` in the CLI's TUI lists this "
            "hook. `PostToolUse` carries `result` from Antigravity App 2.38.0 and CLI 1.5.22 "
            "on, so an agy older than that fires nothing to read."
        )
        return 1

    probe_payloads = 0
    verdicts: list[str] = []
    for path in payloads:
        raw = path.read_text(errors="replace")
        seen = classify(raw, config)
        if seen["verdict"] not in ("other-tool", "unreadable"):
            probe_payloads += 1
        verdicts.append(seen["verdict"])
        print(f"\n{path.name}")
        print(f"  tool:      {seen['tool'] or '(none named)'}")
        print(f"  keys:      {', '.join(seen['keys']) or '(payload is not an object)'}")
        print(f"  text:      {', '.join(seen['text_paths']) or '(no text marker)'}")
        print(f"  item meta: {', '.join(seen['item_meta_paths']) or '(no marker)'}")
        print(f"  result meta: {', '.join(seen['result_meta_paths']) or '(no marker)'}")
        print(f"  verdict:   {VERDICT_TEXT[seen['verdict']]}")

    print("\nsummary")
    if probe_payloads == 0:
        print(
            "  the hook ran and no probe call was among its payloads -- the MCP server did "
            "not get a tool call, so `_meta` was not tested. Send the prompt again, naming "
            f"the `{TOOL_NAME}` tool of `{SERVER_NAME}`."
        )
        return 1
    for name in ("delivered", "text-only", "absent"):
        count = verdicts.count(name)
        if count:
            print(f"  {VERDICT_TEXT[name]} ({count} of {probe_payloads} probe payload(s))")
    print(
        "\n  what is owed: the payload files above, or this output. They are the answer to "
        "whether Antigravity can carry `session_ends` at all; the design decision that "
        "follows belongs to whoever owns the issue, not to this script."
    )
    return 0


# --- selftest ----------------------------------------------------------------------


def selftest() -> int:
    """Exercise both halves of this script without a CLI or a login."""
    failures: list[str] = []

    def check(condition: bool, what: str) -> None:
        print(("ok   " if condition else "FAIL ") + what)
        if not condition:
            failures.append(what)

    with tempfile.TemporaryDirectory() as temporary:
        directory = Path(temporary)
        setup(directory, force=True)
        config = load_config(directory)
        check(
            (directory / ".agents" / "hooks.json").is_file()
            and (directory / ".agents" / "mcp_config.json").is_file(),
            "setup writes both workspace-level files",
        )

        # A directory this was pointed at by mistake: both workspace files are guarded,
        # because replacing either silently would take a project's own servers or hooks.
        def refuses(action) -> bool:
            try:
                action()
            except SystemExit:
                return True
            return False

        guarded = directory / "guarded"
        (guarded / ".agents").mkdir(parents=True)
        foreign = guarded / ".agents" / "mcp_config.json"
        foreign.write_text(json.dumps({"mcpServers": {"real-project": {"command": "real"}}}))
        check(refuses(lambda: setup(guarded, force=False)), "setup refuses a foreign mcp_config.json")
        check(
            list(json.loads(foreign.read_text())["mcpServers"]) == ["real-project"],
            "the refusal leaves the foreign mcp_config.json as it was",
        )
        setup(guarded, force=True)
        check(names_probe_server(foreign), "--force replaces a foreign mcp_config.json")

        foreign_hooks = directory / "foreign-hooks"
        (foreign_hooks / ".agents").mkdir(parents=True)
        (foreign_hooks / ".agents" / "hooks.json").write_text("{}")
        check(
            refuses(lambda: setup(foreign_hooks, force=False)),
            "setup refuses a foreign hooks.json",
        )

        # The server, spoken to exactly as a CLI would: newline-delimited JSON-RPC.
        child = subprocess.Popen(
            [sys.executable, str(Path(__file__).resolve()), "serve", str(directory)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        assert child.stdin and child.stdout

        def rpc(message: dict) -> dict:
            child.stdin.write(json.dumps(message) + "\n")
            child.stdin.flush()
            return json.loads(child.stdout.readline())

        initialized = rpc(
            {
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {"protocolVersion": "2025-06-18", "capabilities": {}},
            }
        )
        check("serverInfo" in initialized.get("result", {}), "serve answers initialize")
        listed = rpc({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
        names = [tool["name"] for tool in listed.get("result", {}).get("tools", [])]
        check(TOOL_NAME in names, "serve lists the probe tool")
        called = rpc(
            {"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": TOOL_NAME, "arguments": {}}}
        )
        result = called.get("result", {})
        check(
            f"{MARKER_RESULT_META}-{config['token']}" in json.dumps(result.get("_meta", {})),
            "the result carries its `_meta` marker",
        )
        check(
            result.get("_meta", {}).get("session_ends") is True,
            "the result's `_meta` carries `session_ends: true`",
        )
        check(
            f"{MARKER_TEXT}-{config['token']}" in json.dumps(result.get("content", [])),
            "the result's text carries its marker",
        )
        child.stdin.close()
        child.wait(timeout=10)

        # The classifier, against the three shapes a hook payload could take.
        token = config["token"]
        text = f"{MARKER_TEXT}-{token}"
        meta = f"{MARKER_RESULT_META}-{token}"
        samples = {
            "absent": json.dumps({"toolCall": {"name": "call_mcp_tool"}, "result": text}),
            "text-only": json.dumps(
                {"toolCall": {"name": "call_mcp_tool"}, "result": json.dumps({"content": [{"text": text}], "_meta": {"marker": meta}})}
            ),
            "delivered": json.dumps(
                {"toolCall": {"name": "call_mcp_tool"}, "result": text, "_meta": {"marker": meta}}
            ),
        }
        for expected, payload in samples.items():
            got = classify(payload, config)["verdict"]
            check(got == expected, f"classify calls a {expected} payload {expected} (got {got})")

        # The hook handler, which must leave the caller's output alone and record the bytes.
        child = subprocess.run(
            [sys.executable, str(Path(__file__).resolve()), "capture", str(directory)],
            input=samples["absent"],
            capture_output=True,
            text=True,
        )
        captured = sorted(directory.glob(PAYLOAD_PREFIX + "*.json"))
        check(child.stdout == "{}", "capture answers `{}` so the tool output is unchanged")
        check(
            len(captured) == 1 and captured[0].read_text() == samples["absent"],
            "capture writes the payload byte for byte",
        )
        check(report(directory) == 0, "report reads what capture wrote")

    print("\nselftest: " + ("ok" if not failures else f"{len(failures)} failure(s)"))
    return 0 if not failures else 1


# --- entry point -------------------------------------------------------------------


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description="Check whether Antigravity's PostToolUse hook sees an MCP result's `_meta`."
    )
    parser.add_argument(
        "command",
        nargs="?",
        choices=["setup", "report", "serve", "capture", "selftest"],
        help="omit to set the probe up, or to report on it when it has payloads",
    )
    parser.add_argument("directory", nargs="?", help="workspace the probe lives in")
    parser.add_argument("--dir", dest="directory_flag", help="same as the positional path")
    parser.add_argument("--force", action="store_true", help="replace a foreign hooks.json")
    arguments = parser.parse_args(argv)

    directory = Path(arguments.directory_flag or arguments.directory or default_dir())
    command = arguments.command
    # `serve` and `capture` are called by the CLI with the workspace as their argument, so
    # their position is the probe's, not a subcommand's.
    if command is None:
        command = "report" if list(directory.glob(PAYLOAD_PREFIX + "*.json")) else "setup"
    if command == "setup":
        resolved = setup(directory, arguments.force)
        print(setup_instructions(resolved, load_config(resolved)))
        return 0
    if command == "report":
        return report(directory)
    if command == "serve":
        serve(directory)
        return 0
    if command == "capture":
        capture(directory)
        return 0
    return selftest()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
