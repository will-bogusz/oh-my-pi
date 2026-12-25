import { untilAborted } from "@oh-my-pi/pi-utils";
import { ToolError } from "../tool-errors";
import type { ElementHandle, Page } from "puppeteer-core";
import { isNavigatedContextError } from "./navigation";

/** Default computed-style properties returned by `tab.styles()`. */
const DEFAULT_STYLE_NAMES =
	"font-family font-size font-weight color background-color display visibility opacity position z-index width height margin padding";
export const DEFAULT_STYLE_PROPERTIES: readonly string[] = DEFAULT_STYLE_NAMES.split(" ");

/** JSON-safe element bounds in page coordinates (CSS pixels). */
export interface QueryBox {
	x: number;
	y: number;
	width: number;
	height: number;
}

/** Read-only helpers attached to browser element handles. */
export interface ElementQueryHelpers {
	text(): Promise<string>;
	html(): Promise<string>;
	/** Current form value, or `null` when unsupported. */
	value(): Promise<string | null>;
	attr(name: string): Promise<string | null>;
	styles(props?: string[]): Promise<Record<string, string>>;
	isEnabled(): Promise<boolean>;
	isChecked(): Promise<boolean>;
}

/** Per-operation guard used to keep element query helpers abort-aware. */
export type ElementQueryGuard = <T>(label: string, fn: (signal: AbortSignal) => Promise<T>) => Promise<T>;

// Page-side readers: serialized into the page by `handle.evaluate`, so they must stay self-contained.
const readText = (element: Element): string =>
	((element as unknown as { innerText?: string }).innerText ?? element.textContent ?? "").trim();
const readHtml = (element: Element): string => element.innerHTML;
const readValue = (element: Element): string | null => {
	const candidate = element as Element & { value?: unknown };
	return "value" in candidate && candidate.value != null ? String(candidate.value) : null;
};
const readAttribute = (element: Element, attribute: string): string | null => element.getAttribute(attribute);
const readStyles = (element: Element, properties: string[]): Record<string, string> => {
	const computed = getComputedStyle(element) as unknown as { getPropertyValue(property: string): string };
	return Object.fromEntries(properties.map(property => [property, computed.getPropertyValue(property)]));
};
const readEnabled = (element: Element): boolean =>
	!element.matches(":disabled") && element.getAttribute("aria-disabled") !== "true";
const readChecked = (element: Element): boolean => {
	const candidate = element as Element & { checked?: unknown };
	return typeof candidate.checked === "boolean" ? candidate.checked : element.getAttribute("aria-checked") === "true";
};

/** Run `read` against the first element matching `selector`, or return `missing` when none does. */
async function withFirst<T, M>(
	page: Page,
	selector: string,
	signal: AbortSignal,
	missing: M,
	read: (handle: ElementHandle) => Promise<T>,
): Promise<T | M> {
	const handle = (await untilAborted(signal, () => page.$(selector))) as ElementHandle | null;
	if (!handle) return missing;
	try {
		return await untilAborted(signal, () => read(handle));
	} finally {
		await handle.dispose().catch(() => undefined);
	}
}

/** Return the first matching element's rendered text, or `null`. */
export function queryText(page: Page, selector: string, signal: AbortSignal): Promise<string | null> {
	return withFirst(page, selector, signal, null, handle => handle.evaluate(readText));
}

/** Return the first matching element's inner HTML, or `null`. */
export function queryHtml(page: Page, selector: string, signal: AbortSignal): Promise<string | null> {
	return withFirst(page, selector, signal, null, handle => handle.evaluate(readHtml));
}

/** Return the first matching form element's current value, or `null`. */
export function queryValue(page: Page, selector: string, signal: AbortSignal): Promise<string | null> {
	return withFirst(page, selector, signal, null, handle => handle.evaluate(readValue));
}

/** Return an attribute from the first matching element, or `null`. */
export function queryAttribute(
	page: Page,
	selector: string,
	name: string,
	signal: AbortSignal,
): Promise<string | null> {
	return withFirst(page, selector, signal, null, handle => handle.evaluate(readAttribute, name));
}

/** Count elements matching a selector. */
export async function queryCount(page: Page, selector: string, signal: AbortSignal): Promise<number> {
	const handles = (await untilAborted(signal, () => page.$$(selector))) as ElementHandle[];
	await Promise.all(handles.map(handle => handle.dispose().catch(() => undefined)));
	return handles.length;
}

/** Return the first matching element's bounds, or `null`. */
export function queryBox(page: Page, selector: string, signal: AbortSignal): Promise<QueryBox | null> {
	return withFirst(page, selector, signal, null, handle => handle.boundingBox());
}

/** Return computed styles for the first matching element, or `null`. */
export function queryStyles(
	page: Page,
	selector: string,
	props: string[] | undefined,
	signal: AbortSignal,
): Promise<Record<string, string> | null> {
	return withFirst(page, selector, signal, null, handle =>
		handle.evaluate(readStyles, props ?? [...DEFAULT_STYLE_PROPERTIES]),
	);
}

/** Report whether the first matching element is visible. */
export function queryVisible(page: Page, selector: string, signal: AbortSignal): Promise<boolean> {
	return withFirst(page, selector, signal, false, handle => handle.isVisible());
}

/** Report whether the first matching element is enabled. */
export function queryEnabled(page: Page, selector: string, signal: AbortSignal): Promise<boolean> {
	return withFirst(page, selector, signal, false, handle => handle.evaluate(readEnabled));
}

/** Report whether the first matching element is checked. */
export function queryChecked(page: Page, selector: string, signal: AbortSignal): Promise<boolean> {
	return withFirst(page, selector, signal, false, handle => handle.evaluate(readChecked));
}

/** Attach browser-tool query methods to a Puppeteer element handle. */
export function enrichElementQueries<T extends ElementHandle>(
	handle: T,
	guard: ElementQueryGuard,
): T & ElementQueryHelpers {
	const enriched = handle as T & ElementQueryHelpers;
	const run = <R>(label: string, read: () => Promise<R>): Promise<R> =>
		guard(label, signal => untilAborted(signal, read));
	enriched.text = () => run("handle.text()", () => handle.evaluate(readText));
	enriched.html = () => run("handle.html()", () => handle.evaluate(readHtml));
	enriched.value = () => run("handle.value()", () => handle.evaluate(readValue));
	enriched.attr = name => run("handle.attr()", () => handle.evaluate(readAttribute, name));
	enriched.styles = props =>
		run("handle.styles()", () => handle.evaluate(readStyles, props ?? [...DEFAULT_STYLE_PROPERTIES]));
	enriched.isEnabled = () => run("handle.isEnabled()", () => handle.evaluate(readEnabled));
	enriched.isChecked = () => run("handle.isChecked()", () => handle.evaluate(readChecked));
	return enriched;
}

/**
 * Page-side: texts shown in the open shadow roots inside `element` (the body when null), which its `innerText` leaves
 * out. Each is the `innerText` of the largest elements that hold no slot and no component: around one, `innerText`
 * would run together text that something is shown between. Getters come from the prototypes because a form's own
 * properties are its controls' names. Self-contained, so backends that run page script embed its source.
 */
export function shadowTexts(element: Element | null): string[] {
	type PageNode = object;
	type Walker = { firstChild(): PageNode | null; nextSibling(): PageNode | null; nextNode(): PageNode | null };
	type PageClass<T = object> = { new (): object; prototype: T };
	const page = globalThis as unknown as {
		document: { body: PageNode | null };
		Document: PageClass<{ createTreeWalker(root: PageNode, show: number): Walker }>;
		Node: PageClass;
		Element: PageClass<{ checkVisibility?(): boolean }>;
		HTMLElement: PageClass;
	};
	const getter = (type: PageClass, name: string) => Object.getOwnPropertyDescriptor(type.prototype, name)?.get;
	const shadowRoot = getter(page.Element, "shadowRoot");
	const localName = getter(page.Element, "localName");
	const parentNode = getter(page.Node, "parentNode");
	const innerText = getter(page.HTMLElement, "innerText");
	const { checkVisibility } = page.Element.prototype;
	const { createTreeWalker } = page.Document.prototype;
	const target = element ?? page.document.body;
	const texts: string[] = [];
	// An xpath `text()` selector finds a Text node, which holds no elements.
	if (!(target instanceof page.Element)) return texts;
	if (!shadowRoot || !localName || !parentNode || !innerText || !checkVisibility) return texts;

	const elementsIn = (root: PageNode) => createTreeWalker.call(page.document, root, 1);
	// Slots, components (a closed root cannot be seen, so any custom element counts), and every element around one.
	const interrupted = new Set<PageNode>();
	const visit = (node: PageNode): void => {
		const root: PageNode | null = shadowRoot.call(node);
		const name: string = localName.call(node);
		if (root || name === "slot" || name.includes("-")) {
			for (let up = node; up && !interrupted.has(up); up = parentNode.call(up)) interrupted.add(up);
		}
		if (!root) return;
		visitAll(root);
		read(root);
	};
	const visitAll = (parent: PageNode): void => {
		const elements = elementsIn(parent);
		for (let node = elements.nextNode(); node; node = elements.nextNode()) visit(node);
	};
	const read = (parent: PageNode): void => {
		const children = elementsIn(parent);
		for (let child = children.firstChild(); child; child = children.nextSibling()) {
			// The `innerText` of an element that is not rendered is its `textContent`, hidden text and all.
			if (interrupted.has(child) || !checkVisibility.call(child)) read(child);
			else if (child instanceof page.HTMLElement) texts.push(innerText.call(child).trim());
		}
	};
	visit(target);
	visitAll(target);
	return texts;
}

/**
 * Wait until text appears in the document body or a scoped element, or in an open shadow root inside it. `exact`
 * compares the whole text, which only `innerText` gives, so it leaves shadow roots out.
 */
export async function waitForPageText(
	page: Page,
	text: string,
	opts: { timeout: number; selector?: string; exact?: boolean; signal: AbortSignal },
): Promise<void> {
	const deadline = Date.now() + opts.timeout;
	const { selector, signal } = opts;
	const readBody = () =>
		page.evaluate(
			() =>
				(globalThis as unknown as { document: { body?: { innerText?: string } } }).document.body?.innerText ?? "",
		);
	while (Date.now() <= deadline) {
		try {
			const content = selector ? await queryText(page, selector, signal) : await untilAborted(signal, readBody);
			const candidate = content?.trim();
			if (opts.exact ? candidate === text : candidate?.includes(text)) return;
			if (!opts.exact) {
				const inShadow = selector
					? await withFirst(page, selector, signal, [], handle => handle.evaluate(shadowTexts))
					: await untilAborted(signal, () => page.evaluate(shadowTexts, null));
				if (inShadow.some(shown => shown.includes(text))) return;
			}
		} catch (error) {
			// The text may well be on the page a navigation is bringing in; read that one on the next poll.
			if (signal.aborted || !isNavigatedContextError(error)) throw error;
		}
		await untilAborted(signal, () => Bun.sleep(Math.min(100, Math.max(1, deadline - Date.now()))));
	}
	throw new ToolError(`tab.waitForText(${JSON.stringify(text)}) timed out after ${opts.timeout}ms`);
}
