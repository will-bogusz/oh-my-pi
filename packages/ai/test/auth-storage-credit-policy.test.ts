import { afterEach, beforeEach, describe, expect, test, vi } from "bun:test";
import {
	type AuthAccountPolicies,
	AuthStorage,
	type CreditSpendRequest,
	SqliteAuthCredentialStore,
} from "@oh-my-pi/pi-ai/auth-storage";
import { CreditSpendDeniedError } from "@oh-my-pi/pi-ai/error";
import * as oauthUtils from "@oh-my-pi/pi-ai/registry/oauth";
import type { OAuthCredentials } from "@oh-my-pi/pi-ai/registry/oauth/types";
import type { UsageCredits, UsageLimit, UsageProvider, UsageReport } from "@oh-my-pi/pi-ai/usage";
import { TempDir } from "@oh-my-pi/pi-utils/temp";
import { oauthCredential } from "./helpers/uai1";

// Codex accounts whose included usage is spent keep serving on purchased
// credits; `auth.accountPolicies[].overage` / `creditFloor` decide whether a
// request may spend them. Reports below have the shape the Codex usage
// provider produces: a spent window that credits fund reads "warning", not
// "exhausted", and the plan verdict reads allowed.

const P = "openai-codex" as const;
const HOUR = 3_600_000;
const WEEK = 7 * 24 * HOUR;

let dir: TempDir;
let store: SqliteAuthCredentialStore;
let storage: AuthStorage | undefined;
const usage = new Map<string, UsageReport | null>();
const base = Date.now();

function window(key: "primary" | "secondary", used: number, credits: boolean): UsageLimit {
	const durationMs = key === "primary" ? 5 * HOUR : WEEK;
	return {
		id: `${P}:${key}`,
		label: key,
		scope: { provider: P, windowId: key, shared: true },
		window: { id: key, label: key, durationMs, resetsAt: base + (key === "primary" ? 2 * HOUR : 3 * 24 * HOUR) },
		amount: { unit: "percent", used: used * 100, limit: 100, usedFraction: used, remainingFraction: 1 - used },
		status: used >= 1 ? (credits ? "warning" : "exhausted") : "ok",
	};
}

/**
 * Account `id` with its weekly window at `weekUsed`; `credits` is the report's purchased-credit block
 * and `metadata` adds to what the Codex provider records (`source`, `headersUpdatedAt`, `planType`).
 */
function setReport(id: string, weekUsed: number, credits?: UsageCredits, metadata?: Record<string, unknown>): void {
	const funded = credits !== undefined && (credits.hasCredits === true || credits.unlimited === true);
	usage.set(id, {
		provider: P,
		fetchedAt: Date.now(),
		limits: [window("primary", 0.2, funded), window("secondary", weekUsed, funded)],
		...(credits ? { credits } : {}),
		metadata: { accountId: id, allowed: weekUsed < 1 || funded, limitReached: weekUsed >= 1 && !funded, ...metadata },
	});
}

const spentOnCredits = (balance: string | null = "120.5"): UsageCredits => ({
	balance,
	unit: "credits",
	hasCredits: true,
	includedUsageAllowed: false,
	funding: "credits",
});

async function setup(policies: AuthAccountPolicies, accounts: string[]): Promise<AuthStorage> {
	const usageProvider: UsageProvider = {
		id: P,
		async fetchUsage(params) {
			const id = params.credential.accountId;
			return id ? (usage.get(id) ?? null) : null;
		},
	};
	const auth = (storage = new AuthStorage(store, {
		usageProviderResolver: provider => (provider === P ? usageProvider : undefined),
		accountPolicies: policies,
	}));
	await auth.credentials.set(
		P,
		accounts.map(id =>
			oauthCredential(id, { expires: Date.now() + WEEK, accountId: id, email: `${id}@example.com` }),
		),
	);
	return auth;
}

/** The account that serves the request, or the error it fails with before anything is sent. */
async function resolve(
	auth: AuthStorage,
	session: string,
	approveCreditSpend?: (request: CreditSpendRequest) => Promise<boolean>,
	modelId?: string,
): Promise<string | unknown> {
	return auth.keys.getWithCredential(P, session, { approveCreditSpend, modelId }).then(
		resolved => resolved?.apiKey.replace(/^api-/, ""),
		error => error,
	);
}

beforeEach(async () => {
	dir = await TempDir.create();
	store = await SqliteAuthCredentialStore.open(dir.join("agent.db"));
	usage.clear();
	vi.spyOn(Date, "now").mockImplementation(() => base);
	vi.spyOn(oauthUtils, "getOAuthApiKey").mockImplementation(async (provider, all) => {
		const credential = all[provider] as OAuthCredentials | undefined;
		return credential?.accountId ? { apiKey: `api-${credential.accountId}`, newCredentials: credential } : null;
	});
});

afterEach(async () => {
	vi.restoreAllMocks();
	if (storage) storage.close();
	else store?.close();
	storage = undefined;
	await dir?.remove();
});

describe("accountPolicies overage", () => {
	const never = (id: string): AuthAccountPolicies => [{ provider: P, account: { accountId: id }, overage: "never" }];

	test("skips a never account on credits even as the session's explicit pin", async () => {
		setReport("a", 1, spentOnCredits());
		setReport("b", 0.4);
		const auth = await setup(never("a"), ["a", "b"]);
		const a = auth.oauth.accounts(P).find(account => account.accountId === "a")!;
		expect(auth.sessions.pin(P, "S1", a.credentialId)).toBe(true);
		expect(await resolve(auth, "S1")).toBe("b");
	});

	test("fails before minting a token when the only account would spend credits", async () => {
		setReport("a", 1, spentOnCredits());
		const auth = await setup(never("a"), ["a"]);
		const denied = await resolve(auth, "S1");
		expect(denied).toBeInstanceOf(CreditSpendDeniedError);
		expect((denied as CreditSpendDeniedError).accounts).toEqual([{ account: "a@example.com", reason: "never" }]);
		expect((denied as CreditSpendDeniedError).includedResetsAt).toBe(base + 3 * 24 * HOUR);
		expect(oauthUtils.getOAuthApiKey).not.toHaveBeenCalled();
	});

	test("spends credits as on main without an overage policy", async () => {
		setReport("a", 1, spentOnCredits());
		const auth = await setup([{ provider: P, account: { accountId: "a" }, priority: 1 }], ["a"]);
		expect(await resolve(auth, "S1")).toBe("a");
	});

	test.each([
		{ label: "no report", report: () => usage.set("a", null) },
		{ label: "a header-only snapshot", report: () => setReport("a", 1, undefined, { source: "ratelimit-headers" }) },
		{
			label: "an older broker allowing a spent window without reporting credits",
			report: () =>
				usage.set("a", {
					provider: P,
					fetchedAt: base,
					limits: [window("secondary", 1, true)],
					metadata: { accountId: "a", allowed: true, limitReached: false },
				}),
		},
		{
			label: "a credit-funded plan with no current window",
			report: () => usage.set("a", { provider: P, fetchedAt: base, limits: [], credits: spentOnCredits() }),
		},
		{
			label: "no included verdict nor measured window",
			report: () =>
				usage.set("a", {
					provider: P,
					fetchedAt: base,
					limits: [],
					credits: { balance: "10", unit: "credits", hasCredits: true, funding: "unknown" },
				}),
		},
	])("fails closed on $label", async ({ report }) => {
		report();
		const auth = await setup(never("a"), ["a"]);
		const denied = await resolve(auth, "S1");
		expect((denied as CreditSpendDeniedError).accounts).toEqual([{ account: "a@example.com", reason: "unknown" }]);
	});

	const included: UsageCredits = { ...spentOnCredits(), includedUsageAllowed: true, funding: "included" };
	test.each([
		{ label: "included usage is left", weekUsed: 0.7, credits: included, headers: false, served: true },
		// The full report's own verdict stands at a window it rounds to 100%.
		{ label: "the full report says included at 100%", weekUsed: 1, credits: included, headers: false, served: true },
		// Response headers moved the window to 100% after the full report's verdict.
		{ label: "headers show a window spent since", weekUsed: 1, credits: included, headers: true, served: false },
		// The spent window reset after the credits verdict, so the report no longer carries it.
		{ label: "a spent window reset since", weekUsed: 0.1, credits: spentOnCredits(), headers: false, served: true },
	])("decides a never account when $label", async ({ weekUsed, credits, headers, served }) => {
		setReport("a", weekUsed, credits, headers ? { headersUpdatedAt: base } : undefined);
		const auth = await setup(never("a"), ["a"]);
		const result = await resolve(auth, "S1");
		if (served) expect(result).toBe("a");
		else expect((result as CreditSpendDeniedError).accounts).toEqual([{ account: "a@example.com", reason: "never" }]);
	});
});

describe("accountPolicies overage ask", () => {
	const ask: AuthAccountPolicies = [{ provider: P, account: { accountId: "a" }, overage: "ask" }];

	test("serves an included sibling without asking", async () => {
		setReport("a", 1, spentOnCredits());
		setReport("b", 0.5);
		const auth = await setup(ask, ["a", "b"]);
		const approve = vi.fn(async (_request: CreditSpendRequest) => true);
		expect(await resolve(auth, "S1", approve)).toBe("b");
		expect(approve).not.toHaveBeenCalled();
	});

	test("never asks about an account the model's plan requirement turns away", async () => {
		setReport("a", 1, spentOnCredits(), { planType: "free" });
		setReport("b", 1, undefined, { planType: "pro" });
		// B's included usage is spent too, so the first pass reaches A before B serves as a last resort.
		const auth = await setup(ask, ["a", "b"]);
		const approve = vi.fn(async (_request: CreditSpendRequest) => true);
		expect(await resolve(auth, "S1", approve, "gpt-6.3-astra")).toBe("b");
		expect(approve).not.toHaveBeenCalled();
	});

	test("asks once per request and serves on approval", async () => {
		setReport("a", 1, spentOnCredits());
		const auth = await setup(ask, ["a"]);
		const approve = vi.fn(async (_request: CreditSpendRequest) => true);
		expect(await resolve(auth, "S1", approve)).toBe("a");
		expect(approve.mock.calls).toEqual([
			[{ provider: P, account: "a@example.com", balance: "120.5", includedResetsAt: base + 3 * 24 * HOUR }],
		]);
	});

	test("withholds the account when the request cannot ask or the user declines", async () => {
		setReport("a", 1, spentOnCredits());
		const auth = await setup(ask, ["a"]);
		const unasked = await resolve(auth, "S1");
		expect((unasked as CreditSpendDeniedError).accounts[0]?.reason).toBe("unasked");
		const declined = await resolve(auth, "S2", async () => false);
		expect((declined as CreditSpendDeniedError).accounts[0]?.reason).toBe("declined");
		// A model availability probe never asks and reports no key.
		expect(await auth.keys.get(P, "S3")).toBeUndefined();
	});
});

describe("accountPolicies creditFloor", () => {
	test.each([
		{ label: "50.01", balance: "50.01", served: true },
		{ label: "50", balance: "50", served: false },
		{ label: "not reported", balance: null, served: false },
	])("balance $label against a floor of 50", async ({ balance, served }) => {
		setReport("a", 1, spentOnCredits(balance));
		const auth = await setup([{ provider: P, account: { accountId: "a" }, creditFloor: 50 }], ["a"]);
		const result = await resolve(auth, "S1");
		if (served) expect(result).toBe("a");
		else
			expect((result as CreditSpendDeniedError).accounts).toEqual([
				{ account: "a@example.com", reason: "floor", balance, creditFloor: 50 },
			]);
	});
});
