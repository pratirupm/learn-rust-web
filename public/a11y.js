// Small a11y repairs for Starlight widgets and Expressive Code.
(() => {
	const setupMenu = () => {
		const button = document.querySelector('.sl-menu-button');
		const sidebar = document.querySelector('#starlight__sidebar');
		if (!button || !sidebar) return;
		if (button.dataset.a11yReady === 'true') return;

		button.dataset.a11yReady = 'true';
		button.setAttribute('aria-controls', sidebar.id);

		const sync = () => {
			const open = sidebar.matches(':popover-open') || sidebar.hasAttribute('data-open');
			button.setAttribute('aria-expanded', String(open));
		};

		button.addEventListener('click', () => setTimeout(sync, 0));
		sidebar.addEventListener('toggle', sync);
		sync();
	};

	const labelSearchDialog = () => {
		const dialog = document.querySelector('dialog');
		if (dialog && !dialog.hasAttribute('aria-label')) {
			dialog.setAttribute('aria-label', 'Search');
		}

		const input = document.querySelector('.pagefind-ui__search-input');
		if (input && !input.hasAttribute('aria-label')) {
			input.setAttribute('aria-label', 'Search');
		}

		const clear = document.querySelector('.pagefind-ui__search-clear');
		if (clear) {
			const visible =
				getComputedStyle(clear).opacity !== '0' &&
				clear.offsetParent !== null;
			if (visible) {
				clear.removeAttribute('tabindex');
				clear.removeAttribute('aria-hidden');
			} else {
				clear.setAttribute('tabindex', '-1');
				clear.setAttribute('aria-hidden', 'true');
			}
		}

		const message = document.querySelector('.pagefind-ui__message');
		if (message && !message.hasAttribute('role')) {
			message.setAttribute('role', 'status');
			message.setAttribute('aria-live', 'polite');
		}
	};

	const setupTabs = () => {
		const headings = [...document.querySelectorAll('h1, h2, h3, h4, h5, h6')];
		document.querySelectorAll('[role="tablist"]').forEach((list) => {
			if (list.dataset.a11yReady !== 'true') {
				list.dataset.a11yReady = 'true';

				const preceding = headings.findLast(
					(heading) => heading.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING,
				);
				if (preceding && !list.hasAttribute('aria-label')) {
					list.setAttribute('aria-label', preceding.textContent.trim());
				}

				list.querySelectorAll('[role="tab"]').forEach((tab) => {
					const href = tab.getAttribute('href');
					if (href?.startsWith('#') && !tab.hasAttribute('aria-controls')) {
						tab.setAttribute('aria-controls', href.slice(1));
					}
				});
			}
		});
	};

	let codeIndex = 0;

	const labelCode = () => {
		document.querySelectorAll('.expressive-code figure.frame').forEach((frame) => {
			const pre = frame.querySelector('pre');
			if (!pre) return;

			if (!pre.hasAttribute('aria-label')) {
				const title = frame.querySelector('.header .title')?.textContent.trim();
				const terminal = frame.querySelector('.header .sr-only')?.textContent.trim();
				codeIndex += 1;
				pre.setAttribute(
					'aria-label',
					title
						? `Code: ${title} (${codeIndex})`
						: `${terminal ?? 'Code block'} (${codeIndex})`,
				);
			}

			frame
				.querySelectorAll('button[title="Copy to clipboard"]')
				.forEach((button) => button.setAttribute('aria-label', 'Copy code to clipboard'));
		});
	};

	const markScrollableCode = () => {
		document.querySelectorAll('.expressive-code pre').forEach((pre) => {
			pre.closest('.frame')?.classList.toggle('is-scrollable', pre.scrollWidth > pre.clientWidth + 1);
		});
	};

	const setupSidebar = () => {
		const sidebar = document.querySelector('#starlight__sidebar');
		if (!sidebar) return;
		const current = sidebar.querySelector('a[aria-current="page"]');
		if (!current) return;
		if (sidebar.dataset.currentReady === 'true') return;
		sidebar.dataset.currentReady = 'true';

		const active = current.closest('details');
		sidebar.querySelectorAll('details').forEach((group) => {
			if (group !== active) group.open = false;
		});
		if (active) {
			active.open = true;
			active.scrollIntoView({ block: 'center' });
		}
	};

	const trapDialog = () => {
		const dialog = document.querySelector('dialog');
		if (!dialog || dialog.dataset.trapReady === 'true') return;
		dialog.dataset.trapReady = 'true';
		dialog.addEventListener('keydown', (event) => {
			if (event.key !== 'Tab') return;
			const focusable = [
				...dialog.querySelectorAll(
					'a[href], button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex="-1"])',
				),
			].filter((element) => element.offsetParent !== null);
			if (focusable.length === 0) return;
			const first = focusable[0];
			const last = focusable[focusable.length - 1];
			if (event.shiftKey && document.activeElement === first) {
				event.preventDefault();
				last.focus();
			} else if (!event.shiftKey && document.activeElement === last) {
				event.preventDefault();
				first.focus();
			}
		});
	};

	const setup = () => {
		setupMenu();
		setupSidebar();
		trapDialog();
		labelSearchDialog();
		setupTabs();
		labelCode();
		markScrollableCode();
	};

	setup();
	window.addEventListener('load', setup);
	window.addEventListener('resize', markScrollableCode);

	const observer = new MutationObserver(setup);
	observer.observe(document.documentElement, { childList: true, subtree: true });
	document.addEventListener('click', () => setTimeout(setup, 0));
})();
