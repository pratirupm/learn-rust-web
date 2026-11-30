#!/usr/bin/env bun
/**
 * Report Rust terms used in prose or code before the chapter that introduces
 * them. Every occurrence is checked; navigation lines are not teaching text.
 */
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

const root = process.cwd();
const docs = join(root, 'src/content/docs');

// Reading order for Part 1 only. All later chapters come after these intros.
const order = [
	'part-1/a-program-you-can-run',
	'part-1/values-and-functions',
	'part-1/ownership-and-moves',
	'part-1/borrowing-and-references',
	'part-1/structs-enums-and-match',
	'part-1/tests-result-errors',
	'part-1/collections-iterators-closures',
	'part-1/modules-crates-traits',
	'part-1/async-without-magic',
];

type Concept = { name: string; pattern: RegExp; introduced: string };

const concepts: Concept[] = [
	{ name: 'ownership', pattern: /\bownership\b/gi, introduced: 'part-1/ownership-and-moves' },
	{ name: 'borrow', pattern: /\bborrow(?:ing|ed|s)?\b/gi, introduced: 'part-1/values-and-functions' },
	{ name: 'struct', pattern: /\bstructs?\b/gi, introduced: 'part-1/structs-enums-and-match' },
	{ name: 'enum', pattern: /\benums?\b/gi, introduced: 'part-1/structs-enums-and-match' },
	{ name: 'trait', pattern: /\btraits?\b/gi, introduced: 'part-1/ownership-and-moves' },
	{ name: 'Option', pattern: /\bOption\b/g, introduced: 'part-1/structs-enums-and-match' },
	{ name: 'Result', pattern: /\bResult\b/g, introduced: 'part-1/tests-result-errors' },
	{ name: 'Vec', pattern: /\bVec\b/g, introduced: 'part-1/borrowing-and-references' },
	{ name: 'vec!', pattern: /vec!\[/g, introduced: 'part-1/borrowing-and-references' },
	{ name: 'HashMap', pattern: /\bHashMap\b/g, introduced: 'part-1/collections-iterators-closures' },
	{ name: 'iterator', pattern: /\biterators?\b/gi, introduced: 'part-1/collections-iterators-closures' },
	{ name: 'iter', pattern: /\.iter(?:_mut)?\(\)|\.into_iter\(\)/g, introduced: 'part-1/collections-iterators-closures' },
	{ name: 'filter', pattern: /\.filter\(/g, introduced: 'part-1/collections-iterators-closures' },
	{ name: 'closure', pattern: /\bclosures?\b/gi, introduced: 'part-1/collections-iterators-closures' },
	{ name: 'module', pattern: /\bmodules?\b/gi, introduced: 'part-1/a-program-you-can-run' },
	{ name: 'crate', pattern: /\bcrates?\b/gi, introduced: 'part-1/a-program-you-can-run' },
	{ name: 'macro', pattern: /\bmacros?\b/gi, introduced: 'part-1/a-program-you-can-run' },
	{ name: 'async', pattern: /\basync\b/gi, introduced: 'part-1/async-without-magic' },
	{ name: 'future', pattern: /\bfutures?\b/gi, introduced: 'part-1/async-without-magic' },
];

const sources = new Map<string, string[]>();
for (const slug of order) {
	try {
		sources.set(slug, (await readFile(join(docs, `${slug}.md`), 'utf8')).split(/\r?\n/));
	} catch {
		// A missing page is reported by the build/link checker.
	}
}

const findings: string[] = [];

for (const [fileIndex, slug] of order.entries()) {
	const lines = sources.get(slug);
	if (!lines) continue;

	let inFrontmatter = false;
	let frontmatterDone = false;

	for (const [lineIndex, line] of lines.entries()) {
		if (!frontmatterDone && lineIndex === 0 && line.trim() === '---') {
			inFrontmatter = true;
			continue;
		}
		if (inFrontmatter) {
			if (line.trim() === '---') {
				inFrontmatter = false;
				frontmatterDone = true;
			}
			continue;
		}
		if (!frontmatterDone) frontmatterDone = true;

		// Navigation and comments are not teaching prose.
		if (/^\s*Next:/.test(line)) continue;
		if (/^\s*<!--/.test(line)) continue;

		for (const concept of concepts) {
			const introIndex = order.indexOf(concept.introduced);
			if (fileIndex >= introIndex) continue;
			concept.pattern.lastIndex = 0;
			for (const match of line.matchAll(concept.pattern)) {
				findings.push(
					`${slug}:${lineIndex + 1}  ${concept.name}  used before ${concept.introduced}  (${match[0]})`,
				);
			}
		}
	}
}

if (findings.length > 0) {
	for (const finding of findings) console.error(finding);
	console.error(`\n${findings.length} concept-order problem(s).`);
	process.exit(1);
}

console.log(`All concept occurrences are introduced by their chapter (${order.length} pages).`);
