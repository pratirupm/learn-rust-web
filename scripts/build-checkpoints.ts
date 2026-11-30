#!/usr/bin/env bun
/**
 * Build reference/checkpoints/00…12 from the final reference app.
 *
 * Each checkpoint keeps the final modules but registers only the routes that
 * exist at that step. The step's behavior test lives in tests/step.rs. The
 * previous checkpoint is what the checkpoints runner probes to prove the new
 * test fails before the step and passes after it.
 */
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

const root = process.cwd();
const app = join(root, 'reference/todo-web');
const out = join(root, 'reference/checkpoints');
const stepTests = join(root, 'scripts/checkpoint-tests');
const stepSrc = join(root, 'scripts/checkpoint-src');

async function write(path: string, content: string) {
	await mkdir(dirname(path), { recursive: true });
	await writeFile(path, content);
}

async function copy(path: string, dest: string) {
	await mkdir(dirname(dest), { recursive: true });
	await cp(path, dest);
}

async function read(path: string) {
	return readFile(path, 'utf8');
}

const finalWeb = await read(join(app, 'src/web.rs'));
const routerStart = finalWeb.indexOf('pub fn router(pool: SqlitePool) -> Router {');
const routerTail = '\n}\n\n#[derive(Template)]';
const routerEnd = finalWeb.indexOf(routerTail, routerStart);
if (routerStart === -1 || routerEnd === -1) {
	throw new Error('could not locate the router in reference/todo-web/src/web.rs');
}

const routers: Record<number, string> = {
	4: `pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/health", get(health))
        .with_state(AppState { pool })
}`,
	5: `pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .with_state(AppState { pool })
}`,
	6: `pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/health", get(health))
        .with_state(AppState { pool })
}`,
	7: `pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/health", get(health))
        .fallback(not_found)
        .with_state(AppState { pool })
}`,
	8: `pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .route("/health", get(health))
        .fallback(not_found)
        .with_state(AppState { pool })
}`,
	9: `pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .route("/todos/{id}/edit", get(edit_form))
        .route("/todos/{id}", post(update))
        .route("/health", get(health))
        .fallback(not_found)
        .with_state(AppState { pool })
}`,
};

const webFor = (step: number) =>
	finalWeb.slice(0, routerStart) +
	routers[Math.min(Math.max(step, 4), 9)] +
	finalWeb.slice(routerEnd + 2);

const versions = {
	anyhow: '1.0.105',
	askama: '0.16.1',
	axum: '0.8.9',
	serde: '1.0.229',
	sqlx: '0.9.1',
	thiserror: '2.0.21',
	tokio: '1.54.1',
	'tower-http': '0.7.1',
	tracing: '0.1.44',
	'tracing-subscriber': '0.3.23',
	reqwest: '0.13.5',
	tempfile: '3.27.0',
};

function manifest(step: number): string {
	const deps: string[] = [];
	const dev: string[] = [];

	if (step >= 3) {
		deps.push(`anyhow = "${versions.anyhow}"`);
		deps.push(`serde = { version = "${versions.serde}", features = ["derive"] }`);
		deps.push(
			`sqlx = { version = "${versions.sqlx}", features = ["runtime-tokio", "sqlite", "macros"] }`,
		);
		deps.push(`tokio = { version = "${versions.tokio}", features = ["full"] }`);
		dev.push(`tempfile = "${versions.tempfile}"`);
	}
	if (step === 2) {
		// The step-03 probe needs a runtime, a temp dir, and the SQLx types.
		dev.push(`tokio = { version = "${versions.tokio}", features = ["full"] }`);
		dev.push(`tempfile = "${versions.tempfile}"`);
		dev.push(
			`sqlx = { version = "${versions.sqlx}", features = ["runtime-tokio", "sqlite", "macros"] }`,
		);
	}
	if (step === 3) {
		// The step-04 probe drives the router, so the previous step needs the
		// HTTP test stack even though its app code has no routes yet.
		dev.push(`axum = "${versions.axum}"`);
		dev.push(`tower = { version = "0.5.3", features = ["util"] }`);
		dev.push(`http-body-util = "0.1.5"`);
	}
	if (step >= 4) {
		deps.push(`askama = "${versions.askama}"`);
		deps.push(`axum = "${versions.axum}"`);
		deps.push(`thiserror = "${versions.thiserror}"`);
		deps.push(`tower-http = { version = "${versions['tower-http']}", features = ["trace"] }`);
		deps.push(`tracing = "${versions.tracing}"`);
		deps.push(`tracing-subscriber = "${versions['tracing-subscriber']}"`);
		dev.push(`tower = { version = "0.5.3", features = ["util"] }`);
		dev.push(`http-body-util = "0.1.5"`);
	}
	if (step >= 10) {
		dev.push(
			`reqwest = { version = "${versions.reqwest}", default-features = false, features = ["form"] }`,
		);
	}

	const name = `todo-web-step${String(step).padStart(2, '0')}`;
	return `[package]
name = "${name}"
version = "0.1.0"
edition = "2024"

[lib]
name = "todo_web"

[dependencies]
${deps.join('\n')}

[dev-dependencies]
${dev.join('\n')}
`;
}

const lib: Record<number, string> = {
	0: `pub fn placeholder() {}\n`,
	1: `pub mod domain;\n`,
	2: `pub mod domain;\n`,
	3: `pub mod db;\npub mod domain;\n`,
};

const finalLib = await read(join(app, 'src/lib.rs'));

await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });

for (let step = 0; step <= 12; step++) {
	const label = String(step).padStart(2, '0');
	const dest = join(out, label);
	await mkdir(dest, { recursive: true });

	if (step === 12) {
		for (const file of [
			'Cargo.lock',
			'README.md',
			'.gitignore',
			'src/lib.rs',
			'src/main.rs',
			'src/domain.rs',
			'src/db.rs',
			'src/error.rs',
			'src/web.rs',
			'templates/base.html',
			'templates/index.html',
			'templates/edit.html',
			'tests/router.rs',
			'tests/e2e.rs',
		]) {
			await copy(join(app, file), join(dest, file));
		}
		await write(join(dest, 'Cargo.toml'), manifest(step));
		continue;
	}

	await write(join(dest, 'Cargo.toml'), manifest(step));
	if (step >= 2) await copy(join(app, 'Cargo.lock'), join(dest, 'Cargo.lock'));
	await write(
		join(dest, '.gitignore'),
		'/target\n/todos.db*\n',
	);

	if (step === 0) {
		await write(join(dest, 'src/lib.rs'), lib[0]);
	} else if (step <= 2) {
		await write(join(dest, 'src/lib.rs'), lib[step]);
		const domain =
			step === 1
				? join(stepSrc, 'domain-step01.rs')
				: join(stepSrc, 'domain-step02.rs');
		await copy(domain, join(dest, 'src/domain.rs'));
	} else {
		await copy(join(app, 'src/domain.rs'), join(dest, 'src/domain.rs'));
		await copy(join(app, 'src/db.rs'), join(dest, 'src/db.rs'));
	}

	if (step >= 4) {
		await write(join(dest, 'src/lib.rs'), finalLib);
		await write(join(dest, 'src/web.rs'), webFor(step));
		await copy(join(app, 'src/error.rs'), join(dest, 'src/error.rs'));
		await copy(join(app, 'src/main.rs'), join(dest, 'src/main.rs'));
		await copy(join(app, 'templates/index.html'), join(dest, 'templates/index.html'));
		await copy(join(app, 'templates/edit.html'), join(dest, 'templates/edit.html'));
		const base =
			step >= 11
				? join(app, 'templates/base.html')
				: join(stepSrc, 'base-early.html');
		await copy(base, join(dest, 'templates/base.html'));
	}

	if (step >= 1 && step <= 11) {
		await copy(
			join(stepTests, `step${String(step).padStart(2, '0')}.rs`),
			join(dest, 'tests/step.rs'),
		);
	}

	if (step === 3) {
		await write(join(dest, 'src/lib.rs'), lib[3]);
	}
}

console.log('Checkpoints built in reference/checkpoints/00…12.');
