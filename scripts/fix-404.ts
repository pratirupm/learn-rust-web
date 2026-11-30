#!/usr/bin/env bun
import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const file = join(process.cwd(), 'dist/404.html');
const html = await readFile(file, 'utf8');
const withoutCanonical = html.replace(/<link[^>]+rel="canonical"[^>]*>/i, '');
const withNoindex = withoutCanonical.replace(
	/<\/head>/i,
	'<meta name="robots" content="noindex"></head>',
);
await writeFile(file, withNoindex);
console.log('404: removed canonical and added noindex.');
