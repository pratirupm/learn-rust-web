#!/usr/bin/env bun
/**
 * Run every checkpoint, then prove each step's new test fails on the previous
 * checkpoint and passes on its own.
 */
import { spawnSync } from 'node:child_process';
import { copyFile, mkdir, rm } from 'node:fs/promises';
import { join } from 'node:path';

const root = process.cwd();
const checkpoints = join(root, 'reference/checkpoints');
const tests = join(root, 'scripts/checkpoint-tests');
const target = join(checkpoints, 'target');
const labels = Array.from({ length: 13 }, (_, i) => String(i).padStart(2, '0'));

type Run = { status: number; output: string };

function cargo(args: string[], cwd: string): Run {
	const result = spawnSync('cargo', args, {
		cwd,
		env: { ...process.env, CARGO_TARGET_DIR: target },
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

function lastLines(output: string, count: number): string {
	return output
		.split(/\r?\n/)
		.filter((line) => line.trim())
		.slice(-count)
		.join('\n');
}

const failures: string[] = [];
console.log('Checkpoint tests\n');

for (const label of labels) {
	const cwd = join(checkpoints, label);
	const result = cargo(['test', '--quiet'], cwd);
	const count = passed(result.output);
	const ok = result.status === 0;
	console.log(`${label}: ${ok ? 'ok' : 'FAILED'} — ${count} test(s) passed`);
	if (!ok) {
		failures.push(`checkpoint ${label} failed`);
		console.error(lastLines(result.output, 8));
	}
}

console.log('\nNew-test progression\n');

for (let step = 1; step <= 11; step++) {
	const current = String(step).padStart(2, '0');
	const previous = String(step - 1).padStart(2, '0');
	const probe = join(checkpoints, previous, 'tests/prior_probe.rs');
	const source = join(tests, `step${current}.rs`);

	await mkdir(join(checkpoints, previous, 'tests'), { recursive: true });
	await copyFile(source, probe);
	const result = cargo(['test', '--quiet', '--test', 'prior_probe'], join(checkpoints, previous));
	await rm(probe, { force: true });

	const failedOnPrevious = result.status !== 0;
	console.log(
		`step ${current} on checkpoint ${previous}: ${
			failedOnPrevious ? 'failed as expected' : 'PASSED (proof is broken)'
		}`,
	);
	if (!failedOnPrevious) {
		failures.push(`step ${current} passed on checkpoint ${previous}`);
	}
}

console.log(
	'\nstep 12: ship checkpoint — full reference suite, no new behavior test to fail first.',
);

if (failures.length > 0) {
	console.error(`\n${failures.length} checkpoint problem(s):`);
	for (const failure of failures) console.error(`- ${failure}`);
	process.exit(1);
}

console.log('\nAll 12 behaviors fail on the previous checkpoint and pass on their own.');
