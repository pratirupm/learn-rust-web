// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import consoleGrammar from './src/shiki/console-grammar.mjs';

const base = '/learn-rust-web';

// https://astro.build/config
export default defineConfig({
	devToolbar: { enabled: false },
	site: 'https://pratirupm.github.io',
	base,
	markdown: {
		shikiConfig: {
			langs: [consoleGrammar],
			langAlias: {
				console: 'book-console',
			},
		},
	},
	integrations: [
		starlight({
			title: 'Rust Web with Tests',
			description: 'Build a server-rendered todo app, one failing test at a time.',
			customCss: ['./src/styles/fonts.css', './src/styles/custom.css'],
			head: [
				{
					tag: 'script',
					attrs: { src: `${base}/console-colors.js`, defer: true },
				},
				{
					tag: 'script',
					attrs: { src: `${base}/a11y.js`, defer: true },
				},
				{
					tag: 'link',
					attrs: {
						rel: 'preload',
						href: `${base}/fonts/0xProto-Regular.woff2`,
						as: 'font',
						type: 'font/woff2',
						crossorigin: 'anonymous',
					},
				},
				{
					tag: 'link',
					attrs: {
						rel: 'preload',
						href: `${base}/fonts/0xProto-Bold.woff2`,
						as: 'font',
						type: 'font/woff2',
						crossorigin: 'anonymous',
					},
				},
			],
			lastUpdated: true,
			sidebar: [
				{
					label: 'Start here',
					items: [
						{ label: 'Who this is for', slug: 'start/who-this-is-for' },
						{ label: 'What you will build', slug: 'start/what-you-will-build' },
						{ label: 'How this book works', slug: 'start/how-this-book-works' },
						{ label: 'Set up your workbench', slug: 'start/setup' },
					],
				},
				{
					label: 'Part 1 — Types and tests',
					items: [
						{ label: 'One failing test', slug: 'part-1/one-failing-test' },
						{ label: 'A todo is data', slug: 'part-1/a-todo-is-data' },
						{ label: 'A store you can test', slug: 'part-1/a-store-you-can-test' },
					],
				},
				{
					label: 'Part 2 — The front door',
					items: [
						{ label: 'A server that answers', slug: 'part-2/a-server-that-answers' },
						{ label: 'HTML from Rust', slug: 'part-2/html-from-rust' },
						{ label: 'Forms and redirects', slug: 'part-2/forms-and-redirects' },
						{ label: 'Errors become responses', slug: 'part-2/errors-become-responses' },
					],
				},
				{
					label: 'Part 3 — The whole loop',
					items: [
						{ label: 'Read, toggle, delete', slug: 'part-3/read-toggle-delete' },
						{ label: 'Filters and editing', slug: 'part-3/filters-and-editing' },
						{ label: 'From the outside', slug: 'part-3/from-the-outside' },
					],
				},
				{
					label: 'Part 4 — Ship it',
					items: [
						{ label: 'Make it usable', slug: 'part-4/make-it-usable' },
						{ label: 'Ship the app', slug: 'part-4/ship-the-app' },
					],
				},
				{
					label: 'Appendix',
					items: [
						{ label: 'Cargo and SQLx commands', slug: 'appendix/cargo-and-sqlx-commands' },
						{ label: 'Compiler errors', slug: 'appendix/compiler-errors' },
						{ label: 'HTTP status codes', slug: 'appendix/http-status-codes' },
						{ label: 'Glossary', slug: 'appendix/glossary' },
						{ label: 'The finished app', slug: 'appendix/finished-app' },
						{ label: 'Where next', slug: 'appendix/where-next' },
					],
				},
			],
		}),
	],
});
