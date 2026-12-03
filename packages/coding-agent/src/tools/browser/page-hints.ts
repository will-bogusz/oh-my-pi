/**
 * Playwright page members that `tab.run` code reaches for and that neither Chromium's Puppeteer page nor the Tern and
 * WebKit page has, each with what does the job on both. Calling one throws this hint instead of failing with
 * "page.fill is not a function".
 */
export const PLAYWRIGHT_PAGE_HINTS: Readonly<Record<string, string>> = {
	waitForLoadState:
		"wait for the page's content with page.waitForSelector(selector) or page.waitForFunction(fn), or for the navigation an action starts with page.waitForNavigation()",
	fill: "fill a field with page.locator(selector).fill(value) or tab.fill(selector, value)",
	getByText:
		'select by text with a text/ selector, such as page.locator("text/Sign in").click() or tab.click("text/Sign in")',
	getByRole:
		"select by role with a role/ selector, such as page.locator('role/button[name=\"Save\"]').click() or tab.click('role/button[name=\"Save\"]')",
	emulateMedia:
		"set the color scheme with tab.emulate({ colorScheme }); on Chromium it also takes reducedMotion and media",
};
