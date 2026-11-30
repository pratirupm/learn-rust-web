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
	redirects: {
		'/part-1/one-failing-test': '/learn-rust-web/part-2/the-first-app-test/',
		'/part-1/a-todo-is-data': '/learn-rust-web/part-2/a-todo-is-data/',
		'/part-1/a-store-you-can-test': '/learn-rust-web/part-2/a-store-you-can-test/',
		'/part-2/a-server-that-answers': '/learn-rust-web/part-3/a-server-that-answers/',
		'/part-2/html-from-rust': '/learn-rust-web/part-3/html-from-rust/',
		'/part-2/forms-and-redirects': '/learn-rust-web/part-3/forms-and-redirects/',
		'/part-2/errors-become-responses': '/learn-rust-web/part-3/errors-become-responses/',
		'/part-3/read-toggle-delete': '/learn-rust-web/part-4/read-toggle-delete/',
		'/part-3/filters-and-editing': '/learn-rust-web/part-4/filters-and-editing/',
		'/part-3/from-the-outside': '/learn-rust-web/part-4/from-the-outside/',
		'/part-4/make-it-usable': '/learn-rust-web/part-5/make-it-usable/',
		'/part-4/ship-the-app': '/learn-rust-web/part-5/ship-the-app/',
	},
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
					tag: 'meta',
					attrs: { property: 'og:image', content: `${base}/og.png` },
				},
				{
					tag: 'meta',
					attrs: { property: 'og:image:width', content: '1200' },
				},
				{
					tag: 'meta',
					attrs: { property: 'og:image:height', content: '630' },
				},
				{
					tag: 'meta',
					attrs: { name: 'twitter:image', content: `${base}/og.png` },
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
						{ label: 'Rust for programmers', slug: 'start/rust-for-programmers' },
						{ label: 'HTTP, HTML, and SQL', slug: 'start/web-primer' },
						{ label: 'Set up your workbench', slug: 'start/setup' },
					],
				},
				{
					label: 'Part 1 — First Rust',
					items: [
						{ label: 'A program you can run', slug: 'part-1/a-program-you-can-run' },
						{ label: 'Values and functions', slug: 'part-1/values-and-functions' },
						{ label: 'Ownership and moves', slug: 'part-1/ownership-and-moves' },
						{ label: 'Borrowing and references', slug: 'part-1/borrowing-and-references' },
						{ label: 'Structs, enums, and match', slug: 'part-1/structs-enums-and-match' },
						{ label: 'Tests, Result, and errors', slug: 'part-1/tests-result-errors' },
						{ label: 'Collections, iterators, and closures', slug: 'part-1/collections-iterators-closures' },
						{ label: 'Modules, crates, and traits', slug: 'part-1/modules-crates-traits' },
						{ label: 'Async without magic', slug: 'part-1/async-without-magic' },
					],
				},
				{
					label: 'Part 2 — The app’s core',
					items: [
						{ label: 'The first app test', slug: 'part-2/the-first-app-test' },
						{ label: 'A todo is data', slug: 'part-2/a-todo-is-data' },
						{ label: 'A store you can test', slug: 'part-2/a-store-you-can-test' },
					],
				},
				{
					label: 'Part 3 — The front door',
					items: [
						{ label: 'A server that answers', slug: 'part-3/a-server-that-answers' },
						{ label: 'HTML from Rust', slug: 'part-3/html-from-rust' },
						{ label: 'Forms and redirects', slug: 'part-3/forms-and-redirects' },
						{ label: 'Errors become responses', slug: 'part-3/errors-become-responses' },
					],
				},
				{
					label: 'Part 4 — The whole loop',
					items: [
						{ label: 'Read, toggle, delete', slug: 'part-4/read-toggle-delete' },
						{ label: 'Filters and editing', slug: 'part-4/filters-and-editing' },
						{ label: 'From the outside', slug: 'part-4/from-the-outside' },
					],
				},
				{
					label: 'Part 5 — Ship it',
					items: [
						{ label: 'Make it usable', slug: 'part-5/make-it-usable' },
						{ label: 'Ship the app', slug: 'part-5/ship-the-app' },
					],
				},
				{
					label: 'Part 6 — Accounts',
					items: [
						{ label: 'Accounts and the schema', slug: 'part-6/accounts-and-schema' },
						{ label: 'Passwords and signup', slug: 'part-6/passwords-and-signup' },
						{ label: 'Sessions and login', slug: 'part-6/sessions-and-login' },
						{ label: 'Password reset', slug: 'part-6/password-reset' },
						{ label: 'Your todos', slug: 'part-6/your-todos' },
					],
				},
				{
					label: 'Part 7 — Security',
					items: [
						{ label: 'CSRF and form intent', slug: 'part-7/csrf-and-form-intent' },
						{ label: 'Hardening the browser edge', slug: 'part-7/hardening-the-browser-edge' },
						{ label: 'A security review', slug: 'part-7/a-security-review' },
					],
				},
				{
					label: 'Appendix',
					items: [
						{ label: 'Cargo and SQLx commands', slug: 'appendix/cargo-and-sqlx-commands' },
						{ label: 'Rust syntax', slug: 'appendix/rust-syntax' },
						{ label: 'Ownership', slug: 'appendix/ownership-cheatsheet' },
						{ label: 'Compiler errors', slug: 'appendix/compiler-errors' },
						{ label: 'HTTP status codes', slug: 'appendix/http-status-codes' },
						{ label: 'Glossary', slug: 'appendix/glossary' },
						{ label: 'Auth test harness', slug: 'appendix/auth-test-harness' },
						{ label: 'The finished app', slug: 'appendix/finished-app' },
						{ label: 'Where next', slug: 'appendix/where-next' },
					],
				},
			],
		}),
	],
});
