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
		const probe = join(sequence.dir, previous, 'tests/prior_probe.rs');
		await mkdir(join(sequence.dir, previous, 'tests'), { recursive: true });
		await copyFile(sequence.testFile(label), probe);
		if (sequence.template) {
			const content = await readFile(probe, 'utf8');
			const name = await libName(join(sequence.dir, previous));
			await writeFile(probe, content.replaceAll('__CRATE__', name));
		}
		const probeResult = cargo(
			['test', '--quiet', '--test', 'prior_probe'],
			join(sequence.dir, previous),
		);
		await rm(probe, { force: true });

		const infrastructure = /(rust-lld|rmeta|failed to load|error: linking|can't find crate)/i.test(
			probeResult.output,
		);
		const meaningful = /(error\[E\d+\]|test result: FAILED)/.test(
			probeResult.output,
		);
		const failedOnPrevious =
			probeResult.status !== 0 && !infrastructure && meaningful;
		console.log(
			`  new test on ${previous}: ${
				infrastructure
					? 'infrastructure failure (not counted)'
					: failedOnPrevious
						? 'failed as expected'
						: 'PASSED (proof is broken)'
			}`,
		);
		if (!failedOnPrevious) {
			failures.push(
				infrastructure
					? `${sequence.name}: step ${label} probe hit a toolchain/linker error`
					: `${sequence.name}: step ${label} passed on ${previous}`,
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
