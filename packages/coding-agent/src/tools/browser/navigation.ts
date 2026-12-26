import { untilAborted, withTimeout } from "@oh-my-pi/pi-utils";
import { ToolError } from "../tool-errors";
import type { Page, WaitForOptions } from "puppeteer-core";
import { puppeteerTimeoutError } from "./launch";
import { urlPattern } from "./network";

/** Whether `requested` is the address `current` already shows (`https://a.test` is `https://a.test/`). */
export function sameAddress(requested: string, current: string): boolean {
	if (requested === current) return true;
	try {
		return new URL(requested).href === new URL(current).href;
	} catch {
		return false;
	}
}

/**
 * `tab.waitForUrl()`'s pattern as every backend tests it ({@link urlPattern}): a RegExp, a `*` glob compiled to one,
 * or a substring. A predicate function, among others, is refused with a {@link ToolError} before anything waits.
 */
export function parseUrlPattern(pattern: unknown): string | RegExp {
	if (typeof pattern === "string" || pattern instanceof RegExp) return urlPattern(pattern);
	const given = pattern === null ? "null" : typeof pattern === "function" ? "a function" : typeof pattern;
	throw new ToolError(
		`tab.waitForUrl() takes a string the URL contains, a glob with * (**/path), or a RegExp it matches, not ${given}`,
	);
}

declare module "puppeteer-core" {
	interface Frame {
		/** CDP lifecycle events the frame's current document has reached (`@internal` upstream, stripped from published types). */
		readonly _lifecycleEvents: ReadonlySet<string>;
	}
}

/** Navigation lifecycle accepted by history traversal and reload helpers. */
export type NavigationWaitUntil = "load" | "domcontentloaded" | "networkidle0" | "networkidle2";

/** CDP lifecycle event behind each `waitUntil` that is read from the main frame alone. */
const MAIN_FRAME_LIFECYCLE_EVENTS = { load: "load", domcontentloaded: "DOMContentLoaded" } as const;
/** How often the main-frame wait re-reads the frame's lifecycle events. */
const MAIN_FRAME_POLL_MS = 50;
/** How long a navigation with no `waitUntil` of its own keeps waiting for `load` once the page is parsed. */
export const LOAD_GRACE_MS = 2_000;
const NAVIGATED_CONTEXT_ERROR =
	/Execution context was destroyed|Cannot find context with specified id|should belong to the same JavaScript world/;

interface PageNavigationGlobal {
	next?: { router?: { push?: (target: string) => unknown } };
	history: {
		back(): void;
		forward(): void;
		pushState(data: unknown, unused: string, url: string): void;
		readonly state: unknown;
	};
	location: {
		readonly href: string;
		reload(): void;
	};
	document: { readonly readyState: string };
	dispatchEvent(event: unknown): boolean;
	Event: new (type: string) => unknown;
	PopStateEvent: new (type: string, init: { state: unknown }) => unknown;
}

/** What a navigation tells its caller when it returned a parsed page that had not finished loading. */
export function stillLoadingNote(tabName: string): string {
	return `Tab ${JSON.stringify(tabName)} is readable but still loading: something on the page has not finished, so parts may be missing. Wait for what you need, or navigate with waitUntil: "load" (wait_until on open) to wait for all of it.`;
}

/** Invoke `history.back()` inside a browser page. */
export function historyBackInPage(): void {
	(globalThis as unknown as PageNavigationGlobal).history.back();
}

/** Invoke `history.forward()` inside a browser page. */
export function historyForwardInPage(): void {
	(globalThis as unknown as PageNavigationGlobal).history.forward();
}

/** Invoke `location.reload()` inside a browser page. */
export function reloadInPage(): void {
	(globalThis as unknown as PageNavigationGlobal).location.reload();
}

/** Read `location.href` inside a browser page. */
export function locationHrefInPage(): string {
	return (globalThis as unknown as PageNavigationGlobal).location.href;
}

/** Read `document.readyState` inside a browser page. */
export function readyStateInPage(): string {
	return (globalThis as unknown as PageNavigationGlobal).document.readyState;
}

/**
 * Whether one of our own page evaluations failed because a navigation replaced the document whose execution context
 * it targeted: the context was destroyed, was already gone, or a handle belongs to the replaced document's world.
 */
export function isNavigatedContextError(error: unknown): boolean {
	return error instanceof Error && NAVIGATED_CONTEXT_ERROR.test(error.message);
}

/**
 * Wait, at most `timeoutMs`, for a main-frame navigation in flight to replace the document and for the new document
 * to finish parsing. Returns at once when `navigating()` is false, unless `contextLost` says a navigation already
 * took the document an evaluation targeted. Returns false when the wait ran out with `navigating()` still true; a
 * wait that runs out otherwise, or a page that stops answering (a dialog), leaves the page as it is.
 */
export async function waitForMainFrameDocument(
	page: Page,
	navigating: () => boolean,
	timeoutMs: number,
	signal: AbortSignal,
	contextLost = false,
): Promise<boolean> {
	if (!contextLost && !navigating()) return true;
	const deadline = Date.now() + timeoutMs;
	for (;;) {
		let remaining = deadline - Date.now();
		if (navigating()) {
			if (remaining <= 0) return false;
			await untilAborted(signal, () => Bun.sleep(Math.min(MAIN_FRAME_POLL_MS, remaining)));
			continue;
		}
		if (remaining <= 0) return true;
		let state: string;
		try {
			state = await withTimeout(
				page.evaluate(readyStateInPage),
				remaining,
				"document state probe timed out",
				signal,
			);
		} catch (error) {
			if (signal.aborted) throw error;
			if (!isNavigatedContextError(error)) return true;
			state = "loading";
		}
		remaining = deadline - Date.now();
		if (state !== "loading" && !navigating()) return true;
		if (remaining <= 0) return !navigating();
		await untilAborted(signal, () => Bun.sleep(Math.min(MAIN_FRAME_POLL_MS, remaining)));
	}
}

/** Perform Next.js or History API navigation inside a browser page. */
export async function pushStateInPage(destination: string): Promise<string> {
	const root = globalThis as unknown as PageNavigationGlobal;
	const routerPush = root.next?.router?.push;
	if (typeof routerPush === "function") {
		await routerPush.call(root.next?.router, destination);
	} else {
		root.history.pushState({}, "", destination);
		root.dispatchEvent(new root.PopStateEvent("popstate", { state: root.history.state }));
		root.dispatchEvent(new root.Event("navigate"));
	}
	return root.location.href;
}

/**
 * Run `navigate` and wait for the main document to reach `waitUntil`.
 *
 * Puppeteer's `load` and `domcontentloaded` also wait for that event in every child frame
 * that started loading, so one iframe that never finishes (ad, chat widget, challenge) times
 * out a page whose own document is ready. Puppeteer therefore only waits for the commit, and
 * the main frame's lifecycle events, which Puppeteer's own wait reads too, decide the rest.
 * Any other `waitUntil` (`networkidle*`, arrays, invalid values) keeps Puppeteer's own wait,
 * which also validates the value.
 *
 * With no `waitUntil`, the wait is for `load`, but a parsed page gets only {@link LOAD_GRACE_MS} more
 * for it: one image or script that never finishes would otherwise hold a readable page for the whole
 * `timeout`. That time starts over while `leaving` says the page is on its way to another one (a
 * redirect, a sign-in hop). Resolves true when it ended the wait, the page still loading.
 */
export async function navigateMainFrame(
	page: Page,
	waitUntil: WaitForOptions["waitUntil"],
	timeout: number,
	signal: AbortSignal | undefined,
	navigate: (options: WaitForOptions) => Promise<unknown>,
	leaving: () => boolean = () => false,
): Promise<boolean> {
	if (waitUntil !== undefined && waitUntil !== "load" && waitUntil !== "domcontentloaded") {
		await untilAborted(signal, () => navigate({ waitUntil, timeout }));
		return false;
	}
	const deadline = Date.now() + timeout;
	await untilAborted(signal, () => navigate({ waitUntil: [], timeout }));
	const event = MAIN_FRAME_LIFECYCLE_EVENTS[waitUntil ?? "load"];
	let graceEnds: number | undefined;
	for (;;) {
		if (page.isClosed() || !page.browser().connected || page.mainFrame().detached) {
			throw new Error("Navigating frame was detached");
		}
		const reached = page.mainFrame()._lifecycleEvents;
		if (reached.has(event)) return false;
		const now = Date.now();
		if (waitUntil === undefined && reached.has(MAIN_FRAME_LIFECYCLE_EVENTS.domcontentloaded) && !leaving()) {
			graceEnds ??= Math.min(now + LOAD_GRACE_MS, deadline);
			if (now >= graceEnds) return true;
		} else {
			graceEnds = undefined;
		}
		const remaining = (graceEnds ?? deadline) - now;
		if (remaining <= 0) throw puppeteerTimeoutError(`Navigation timeout of ${timeout} ms exceeded`);
		// The last read lands on the deadline, so an event that arrives after it is a timeout.
		await untilAborted(signal, () => Bun.sleep(Math.min(MAIN_FRAME_POLL_MS, remaining)));
	}
}

/** Perform client-side navigation through Next.js when available, otherwise the History API. */
export async function pushState(page: Page, url: string, signal?: AbortSignal): Promise<string> {
	return await untilAborted(signal, () => page.evaluate(pushStateInPage, url));
}
