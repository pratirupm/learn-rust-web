#!/usr/bin/env bun
/**
 * Run every checkpoint sequence, then prove each step's new test fails on the
 * previous checkpoint and passes on its own.
 */
import { spawnSync } from 'node:child_process';
import { copyFile, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const root = process.cwd();
const sharedTarget = join(root, 'reference/checkpoints/target');

type Sequence = {
	name: string;
	dir: string;
	labels: string[];
	/** Index of the last step that has a new behavior test to probe. */
	probeThrough: number;
	testFile: (label: string) => string;
	template?: boolean;
	skipProbes?: number[];
	missingProbeNote?: string;
};

type Run = { status: number; output: string };

function cargo(args: string[], cwd: string): Run {
	const result = spawnSync('cargo', args, {
		cwd,
		env: { ...process.env, CARGO_TARGET_DIR: sharedTarget },
		encoding: 'utf8',
	});
	return {
		status: result.status ?? 1,
		output: `${result.stdout ?? ''}\n${result.stderr ?? ''}`,
	};
}

function passed(output: string): number {
	let total = 0;
	for (const match of output.matchAll(/test result: ok\. (\d+) passed/g)) {
		total += Number(match[1]);
	}
	return total;
}

async function libName(dir: string): Promise<string> {
	const manifest = await readFile(join(dir, 'Cargo.toml'), 'utf8');
	return /\[lib\]\s*name = "([^"]+)"/.exec(manifest)?.[1] ?? '';
}

type ProbeVerdict = { failed: boolean; reason: string };

/**
 * A probe must fail because the previous checkpoint lacks the API under test.
 * A missing external crate, a syntax error, or a linker failure proves nothing.
 */
function probeVerdict(output: string, crateName: string, source: string): ProbeVerdict {
	const local = new Set([crateName, 'std', 'core', 'alloc', 'crate', 'self', 'super']);
	const external = [
		...output.matchAll(
			/(?:cannot find module or crate|unresolved import|use of undeclared crate or module) [`']([A-Za-z_][A-Za-z0-9_]*)/g,
		),
	]
		.map((match) => match[1] ?? '')
		.filter((name) => name.length > 0 && !local.has(name));

	if (external.length > 0) {
		return {
			failed: false,
			reason: `missing external crate(s): ${[...new Set(external)].join(', ')}`,
		};
	}

	if (/test result: FAILED/.test(output)) {
		return { failed: true, reason: 'runtime assertion failed' };
	}

	const code = /error\[(E0412|E0425|E0432|E0433|E0599|E0609|E0616|E0603)\]/.exec(
		output,
	)?.[1];
	if (code && output.includes(crateName)) {
		return { failed: true, reason: `missing API (${code})` };
	}

	const method = /no method named `([^`]+)`/.exec(output)?.[1];
	if (method && source.includes(method)) {
		return { failed: true, reason: `missing method ${method}` };
	}

	return { failed: false, reason: 'no intended missing-symbol diagnostic' };
}

function lastLines(output: string, count: number): string {
	return output
		.split(/\r?\n/)
		.filter((line) => line.trim())
		.slice(-count)
		.join('\n');
}

const pad = (n: number) => String(n).padStart(2, '0');

const sequences: Sequence[] = [
	{
		name: 'Single-user app',
		dir: join(root, 'reference/checkpoints'),
		labels: Array.from({ length: 13 }, (_, i) => pad(i)),
		probeThrough: 11,
		skipProbes: [10],
		testFile: (label) =>
			join(root, 'scripts/checkpoint-tests', `step${label}.rs`),
		missingProbeNote: 'step 12 is the ship checkpoint',
	},
	{
		name: 'First Rust',
		dir: join(root, 'reference/foundation-checkpoints'),
		labels: Array.from({ length: 10 }, (_, i) => `f${pad(i)}`),
		probeThrough: 9,
		template: true,
		testFile: (label) => join(root, 'reference/foundation-checkpoints', label, 'tests/probe_template.rs.in'),
	},
	{
		name: 'Accounts and security',
		dir: join(root, 'reference/auth-checkpoints'),
		labels: Array.from({ length: 9 }, (_, i) => `a${pad(i)}`),
		probeThrough: 7,
		template: true,
		testFile: (label) => join(root, 'reference/auth-checkpoints', label, 'tests/probe_template.rs.in'),
		missingProbeNote: 'a08 is the full authenticated app',
	},
];

const failures: string[] = [];

for (const sequence of sequences) {
	console.log(`\n${sequence.name}\n`);

	for (const [index, label] of sequence.labels.entries()) {
		const cwd = join(sequence.dir, label);
		const result = cargo(['test', '--quiet'], cwd);
		const count = passed(result.output);
		const ok = result.status === 0;
		console.log(`${label}: ${ok ? 'ok' : 'FAILED'} — ${count} test(s) passed`);
		if (!ok) {
			failures.push(`${sequence.name} checkpoint ${label} failed`);
			console.error(lastLines(result.output, 8));
		}

		if (
			index === 0 ||
			index > sequence.probeThrough ||
			sequence.skipProbes?.includes(index)
		) {
			continue;
		}

		const previous = sequence.labels[index - 1] ?? '';
		const previousDir = join(sequence.dir, previous);
		const probe = join(previousDir, 'tests/prior_probe.rs');
		await mkdir(join(previousDir, 'tests'), { recursive: true });
		await copyFile(sequence.testFile(label), probe);
		let crateName = await libName(previousDir);
		let probeSource = await readFile(probe, 'utf8');
		if (sequence.template) {
			if (!crateName) {
				failures.push(`${sequence.name}: step ${previous} has no [lib] name`);
			}
			probeSource = probeSource.replaceAll('__CRATE__', crateName);
			await writeFile(probe, probeSource);
		}

		const probeResult = cargo(
			['test', '--quiet', '--test', 'prior_probe'],
			previousDir,
		);
		await rm(probe, { force: true });

		const infrastructure = /(rust-lld|rmeta|failed to load|error: linking|can't find crate)/i.test(
			probeResult.output,
		);
		const verdict = probeVerdict(
			probeResult.output,
			crateName || 'todo_web',
			probeSource,
		);
		const failedOnPrevious =
			probeResult.status !== 0 && !infrastructure && verdict.failed;
		const ranOrWrongReason =
			probeResult.status === 0
				? 'PASSED (proof is broken)'
				: `failed for the wrong reason: ${verdict.reason}`;
		console.log(
			`  new test on ${previous}: ${
				infrastructure
					? 'infrastructure failure (not counted)'
					: failedOnPrevious
						? `failed as expected (${verdict.reason})`
						: ranOrWrongReason
			}`,
		);
		if (!failedOnPrevious) {
			failures.push(
				infrastructure
					? `${sequence.name}: step ${label} probe hit a toolchain/linker error`
					: probeResult.status === 0
						? `${sequence.name}: step ${label} passed on ${previous}`
						: `${sequence.name}: step ${label} probe failed for the wrong reason (${verdict.reason})`,
			);
		}
	}

	if (sequence.missingProbeNote) {
		console.log(`  note: ${sequence.missingProbeNote}; no prior-step probe.`);
	}
}

if (failures.length > 0) {
	console.error(`\n${failures.length} checkpoint problem(s):`);
	for (const failure of failures) console.error(`- ${failure}`);
	process.exit(1);
}

console.log(
	'\nAll checkpointed behaviors fail on the previous checkpoint and pass on their own.',
);
