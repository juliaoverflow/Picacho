// AGENTS.md's rules that hold for every agent, enforced instead of asked for:
// - blocked: reading or writing .env, writing into target/, `cargo clean`,
//   hand edits to Cargo.lock, `git commit --no-verify`;
// - asked first (blocked without a UI): git push, opening PRs or releases,
//   scripts/release/*, Cargo.toml edits to [patch], deps' sources or rust-version;
// - when a run that changed files ends: scripts/check-quick.sh and
//   `cargo fmt --check`, and a reminder if Rust changed with no clippy or
//   test run after it. One extra turn per prompt at most, and only for
//   failures this run caused (HEAD may already fail check-patches.sh).
// Token use:
// - a read of a file over 100 KB needs offset and a limit of at most
//   1000 lines (display/ui.rs alone is ~250k tokens);
// - cargo build/check/clippy/test/doc run with -q, and cargo's output loses
//   passing tests, Compiling lines and empty test binaries' reports.
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { existsSync, statSync } from "node:fs";
import * as path from "node:path";

type Verdict = { block: true; reason: string } | undefined;

const ENV_FILE = /(^|[\s"'=<>(|;&/])\.env(?=$|[\s"'/;|&)>])/;
const CARGO_CLEAN = /\bcargo\s+(\+\S+\s+)?clean\b/;
const RM_TARGET = /\b(rm|mv|rmdir|unlink|truncate|shred)\b[^|;&\n]*(\s|["'])(\.\/)?target(\/|\s|["']|$)/;
const NO_VERIFY = /\bgit\b[^|;&\n]*\s(commit|push|merge|rebase)\b[^|;&\n]*\s--no-verify\b/;
const OUTWARD: [RegExp, string][] = [
	[/\bgit\b[^|;&\n]*\spush\b/, "git push"],
	[/\bgh\s+(pr\s+(create|merge)|release\s+create|workflow\s+run)\b/, "a GitHub PR, release or workflow"],
	[/(^|[\s"'/])scripts\/release\//, "a release script"],
];
const CARGO_SOURCES = /\[patch|^\s*\w[\w-]*\s*=\s*\{[^}]*\b(path|git|rev)\s*=|rust-version/m;
const BIG_FILE = 100 * 1024;
const MAX_READ_LINES = 1000;
const IMAGE = /\.(png|jpe?g|gif|webp|bmp)$/i;
const CARGO_LOUD = /\bcargo(\s+\+\S+)?\s+(build|check|clippy|test|doc)\b/g;
const CARGO_NOISE = [
	/^test \S+( - should panic)? \.\.\. ok$/,
	/^\s*(Compiling|Checking|Downloaded|Downloading|Fresh|Blocking|Locking|Updating|Documenting)\s/,
	/^\s*(Running|Doc-tests)\s/,
	/^mbx\[progress\]:/,
];

// Drops what tells the model nothing: passing tests, build progress, and
// test binaries that ran nothing ("running 0 tests" ... "0 passed").
export const quietCargo = (text: string): string => {
	const out: string[] = [];
	const lines = text.split("\n");
	for (let i = 0; i < lines.length; i++) {
		const line = lines[i];
		if (CARGO_NOISE.some((re) => re.test(line))) continue;
		if (line === "running 0 tests") {
			let j = i + 1;
			while (j < lines.length && lines[j].trim() === "") j++;
			if (/^test result: ok\. 0 passed; 0 failed/.test(lines[j] ?? "")) {
				i = j;
				continue;
			}
		}
		if (line.trim() === "" && (out.length === 0 || out[out.length - 1].trim() === "")) continue;
		out.push(line);
	}
	return out.join("\n");
};

const changedFiles = async (pi: ExtensionAPI, root: string): Promise<Map<string, string>> => {
	const r = await pi.exec("git", ["status", "--porcelain=v1", "--untracked-files=all"], { cwd: root, timeout: 20000 });
	const out = new Map<string, string>();
	if (r.code !== 0) return out;
	for (const line of r.stdout.split("\n")) {
		if (line.length > 3) out.set(line.slice(3).split(" -> ").pop()!, line.slice(0, 2));
	}
	return out;
};

const quickCheck = async (pi: ExtensionAPI, root: string): Promise<string[]> => {
	const r = await pi.exec("sh", ["scripts/check-quick.sh"], { cwd: root, timeout: 60000 });
	return r.code === 0 ? [] : (r.stdout + r.stderr).split("\n").filter((l) => l.trim());
};

export default function (pi: ExtensionAPI) {
	let root: string | undefined;
	let baselineStatus = new Map<string, string>();
	let baselineCheck: string[] = [];
	let touched = new Set<string>();
	let step = 0;
	let lastRustEdit = -1;
	let lastClippy = -1;
	let lastTest = -1;
	let nudged = false;

	const findRoot = async (ctx: ExtensionContext) => {
		const r = await pi.exec("git", ["rev-parse", "--show-toplevel"], { cwd: ctx.cwd, timeout: 5000 });
		const top = r.code === 0 ? r.stdout.trim() : undefined;
		root = top && existsSync(path.join(top, "scripts/check-quick.sh")) ? top : undefined;
	};

	const inRepo = (p: string, ctx: ExtensionContext) => {
		if (!root) return undefined;
		const abs = path.resolve(ctx.cwd, p.replace(/^@/, ""));
		const rel = path.relative(root, abs);
		return rel.startsWith("..") || path.isAbsolute(rel) ? undefined : rel;
	};

	const askOrBlock = async (ctx: ExtensionContext, what: string, detail: string): Promise<Verdict> => {
		const reason = `${what} needs the user's go-ahead (AGENTS.md). Ask them, then retry.`;
		if (!ctx.hasUI) return { block: true, reason };
		const ok = await ctx.ui.confirm(`Allow ${what}?`, detail.slice(0, 600));
		return ok ? undefined : { block: true, reason: `The user declined ${what}.` };
	};

	pi.on("session_start", async (_event, ctx) => {
		await findRoot(ctx);
	});

	pi.on("before_agent_start", async (event, ctx) => {
		if (event.messageType !== "user") return;
		if (!root) await findRoot(ctx);
		if (!root) return;
		[baselineStatus, baselineCheck] = await Promise.all([changedFiles(pi, root), quickCheck(pi, root)]);
		touched = new Set();
		step = 0;
		lastRustEdit = lastClippy = lastTest = -1;
		nudged = false;
	});

	pi.on("tool_call", async (event, ctx) => {
		if (!root) return;
		step++;
		const input = event.input as Record<string, unknown>;

		if (event.toolName === "read" || event.toolName === "write" || event.toolName === "edit") {
			const rel = typeof input.path === "string" ? inRepo(input.path, ctx) : undefined;
			if (rel === undefined) return;
			if (path.basename(rel) === ".env") {
				return { block: true, reason: ".env holds real secrets: never read or write it. Keys are documented in .env.example." };
			}
			if (event.toolName === "read") {
				const abs = path.join(root, rel);
				const size = existsSync(abs) ? statSync(abs).size : 0;
				const limit = typeof input.limit === "number" ? input.limit : Infinity;
				if (size > BIG_FILE && !IMAGE.test(rel) && limit > MAX_READ_LINES) {
					return {
						block: true,
						reason: `${rel} is ${Math.round(size / 1024)} KB. Find what you need with rg -n first, then read with offset and limit (at most ${MAX_READ_LINES} lines).`,
					};
				}
				return;
			}
			if (rel === "target" || rel.startsWith("target/")) {
				return { block: true, reason: "target/ is a symlink to a shared build cache: don't write into it." };
			}
			if (rel === "Cargo.lock") {
				return { block: true, reason: "Don't edit Cargo.lock by hand: let cargo change it (cargo update -p <crate>)." };
			}
			if (rel === "scripts/size-limits.txt") {
				const v = await askOrBlock(ctx, "a change to the source size limits", "Moving code into a sibling module is the usual fix; raise a limit only with a reason.");
				if (v) return v;
			}
			if (rel === "Cargo.toml") {
				const edits = Array.isArray(input.edits) ? (input.edits as { oldText?: string; newText?: string }[]) : [];
				const text = [input.content, ...edits.flatMap((e) => [e.oldText, e.newText])].filter((t) => typeof t === "string").join("\n");
				if (CARGO_SOURCES.test(text)) {
					const v = await askOrBlock(ctx, "a Cargo.toml change to [patch], dependency sources or rust-version", text);
					if (v) return v;
				}
			}
			touched.add(rel);
			if (rel.endsWith(".rs")) lastRustEdit = step;
			return;
		}

		if (event.toolName !== "bash" || typeof input.command !== "string") return;
		const cmd = input.command;
		if (ENV_FILE.test(cmd)) {
			return { block: true, reason: "This command names .env, which holds real secrets: never read, print or copy it. Use .env.example for keys." };
		}
		if (CARGO_CLEAN.test(cmd) || RM_TARGET.test(cmd)) {
			return { block: true, reason: "target/ is a symlink to a shared build cache: don't clean, remove or move it." };
		}
		if (NO_VERIFY.test(cmd)) {
			return { block: true, reason: "Don't skip the git hooks (--no-verify): fix what they report." };
		}
		for (const [re, what] of OUTWARD) {
			if (re.test(cmd)) {
				const v = await askOrBlock(ctx, what, cmd);
				if (v) return v;
			}
		}
		if (!/(^|\s)(-q|--quiet|-v+|--verbose)(\s|$)/.test(cmd)) input.command = cmd.replace(CARGO_LOUD, "$& -q");
		if (/\bcargo\s+(\+\S+\s+)?clippy\b/.test(cmd)) lastClippy = step;
		if (/\bcargo\s+(\+\S+\s+)?(test|nextest)\b/.test(cmd)) lastTest = step;
	});

	pi.on("tool_result", async (event) => {
		const input = event.input as Record<string, unknown>;
		if (event.toolName !== "bash" || typeof input?.command !== "string" || !/\bcargo\b/.test(input.command)) return;
		let changed = false;
		const content = event.content.map((c) => {
			if (c.type !== "text") return c;
			const text = quietCargo(c.text);
			changed ||= text !== c.text;
			return { ...c, text };
		});
		return changed ? { content } : undefined;
	});

	pi.on("agent_before_settle", async (event, _ctx) => {
		if (!root || nudged) return;
		const now = await changedFiles(pi, root);
		const changed = new Set(touched);
		for (const [f, st] of now) if (baselineStatus.get(f) !== st) changed.add(f);
		if (changed.size === 0) return;
		const rust = [...changed].some((f) => f.endsWith(".rs"));

		const problems: string[] = [];
		const before = new Set(baselineCheck);
		const fresh = (await quickCheck(pi, root)).filter((l) => !before.has(l));
		if (fresh.length) problems.push("scripts/check-quick.sh:\n" + fresh.slice(0, 30).join("\n"));
		if (rust) {
			const fmt = await pi.exec("cargo", ["fmt", "--", "--check", "-l"], { cwd: root, timeout: 180000 });
			if (fmt.code !== 0) {
				const files = [...new Set(fmt.stdout.split("\n").filter((l) => l.trim()).map((l) => path.relative(root!, l)))].slice(0, 20);
				problems.push(`cargo fmt --check fails${files.length ? ` (${files.join(", ")})` : ""}: run cargo fmt.`);
			}
			const stale = (n: number) => n < lastRustEdit || (lastRustEdit < 0 && n < 0);
			if (stale(lastClippy)) problems.push("Rust changed and clippy hasn't run since: cargo clippy --all-targets --locked -- -D warnings");
			if (stale(lastTest)) problems.push("Rust changed and no tests ran since: run the affected subset (cargo test --locked <module>::).");
		}
		if (!problems.length) return;

		nudged = true;
		return {
			entries: [
				...event.entries,
				{
					type: "custom_message",
					customType: "picacho-rules",
					content: `Before finishing (AGENTS.md):\n- ${problems.join("\n- ")}\nFix these, or tell the user why not.`,
					display: true,
				},
			],
			continue: true,
		};
	});
}
