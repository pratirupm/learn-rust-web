#!/usr/bin/env bun
/**
 * Catch Rust terms used before the foundation chapter that introduces them.
 * Start pages and appendices are previews/reference and are not scanned.
 */
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

const root = process.cwd();
const docs = join(root, 'src/content/docs');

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
	'part-2/the-first-app-test',
	'part-2/a-todo-is-data',
	'part-2/a-store-you-can-test',
	'part-3/a-server-that-answers',
	'part-3/html-from-rust',
	'part-3/forms-and-redirects',
	'part-3/errors-become-responses',
	'part-4/read-toggle-delete',
	'part-4/filters-and-editing',
	'part-4/from-the-outside',
	'part-5/make-it-usable',
	'part-5/ship-the-app',
	'part-6/accounts-and-schema',
	'part-6/passwords-and-signup',
	'part-6/sessions-and-login',
	'part-6/password-reset',
	'part-6/your-todos',
	'part-7/csrf-and-form-intent',
	'part-7/hardening-the-browser-edge',
	'part-7/a-security-review',
];

const concepts: Array<{ term: RegExp; introduced: string }> = [
	{ term: /\bownership\b/i, introduced: 'part-1/ownership-and-moves' },
	{ term: /\bborrow(?:ing|ed|s)?\b/i, introduced: 'part-1/borrowing-and-references' },
	{ term: /\bstructs?\b/i, introduced: 'part-1/structs-enums-and-match' },
	{ term: /\benums?\b/i, introduced: 'part-1/structs-enums-and-match' },
	{ term: /\btraits?\b/i, introduced: 'part-1/modules-crates-traits' },
	{ term: /\bResult\b/, introduced: 'part-1/tests-result-errors' },
	{ term: /\bOption\b/, introduced: 'part-1/tests-result-errors' },
	{ term: /\bclosures?\b/i, introduced: 'part-1/collections-iterators-closures' },
	{ term: /\biterators?\b/i, introduced: 'part-1/collections-iterators-closures' },
	{ term: /\bmodules?\b/i, introduced: 'part-1/modules-crates-traits' },
	{ term: /\bcrates?\b/i, introduced: 'part-1/modules-crates-traits' },
	{ term: /\basync\b/i, introduced: 'part-1/async-without-magic' },
	{ term: /\bfutures?\b/i, introduced: 'part-1/async-without-magic' },
	{ term: /\bmacros?\b/i, introduced: 'part-1/a-program-you-can-run' },
];

/** Strip frontmatter and fenced code; prose only. */
function prose(source: string): string {
	return source
		.replace(/^---[\s\S]*?---/, '')
		.replace(/```[\s\S]*?```/g, '')
		.replace(/`[^`]*`/g, '');
}

const files = new Map<string, string>();
for (const slug of order) {
	try {
		files.set(slug, prose(await readFile(join(docs, `${slug}.md`), 'utf8')));
	} catch {
		// A missing page is reported by the link checker/build; skip here.
	}
}

const findings: string[] = [];
const scanFrom = 0;

for (const concept of concepts) {
	if (!files.has(concept.introduced)) {
		findings.push(`${concept.introduced}: foundation page is missing`);
		continue;
	}
	const introAt = order.indexOf(concept.introduced);
	const previews: Record<string, string[]> = {
		'part-1/a-program-you-can-run': ['module', 'crate'],
		'part-1/tests-result-errors': ['closure', 'iterator', 'crate', 'trait', 'module'],
		'part-1/modules-crates-traits': ['async'],
		'part-1/collections-iterators-closures': ['crate', 'trait', 'module'],
		'part-1/values-and-functions': ['ownership', 'borrow'],
		'part-1/ownership-and-moves': ['struct', 'enum', 'trait', 'borrow'],
		'part-1/borrowing-and-references': ['Option', 'Vec', 'struct', 'enum'],
		'part-1/structs-enums-and-match': ['iterator', 'closure', 'trait', 'Result', 'module'],
	};
	for (let i = scanFrom; i < order.length; i++) {
		const slug = order[i] ?? '';
		if (i >= introAt) break;
		const text = files.get(slug);
		if (!text) continue;
		const match = concept.term.exec(text);
		if (match) {
			const key = match[0].toLowerCase();
			if (
				previews[slug]?.some((allowed) => {
					const value = allowed.toLowerCase();
					return key === value || key.startsWith(value) || value.startsWith(key);
				})
			) {
				continue;
			}
			findings.push(
				`${slug}: uses "${match[0]}" before ${concept.introduced}`,
			);
			break;
		}
	}
}

if (findings.length) {
	for (const finding of findings) console.error(finding);
	console.error(`\n${findings.length} concept-order problem(s).`);
	process.exit(1);
}

console.log(`Concept order is clean across ${files.size} pages.`);
