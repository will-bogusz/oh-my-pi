import { describe, expect, it } from "bun:test";
import type { UsageLimit, UsageReport } from "@oh-my-pi/pi-ai";
import { claudeProfilePlan } from "@oh-my-pi/pi-ai/usage/claude";
import { buildProviderCards } from "../../../../src/ui/overlays/panels/usage-dashboard-model";

const NOW = Date.parse("2026-01-01T00:00:00.000Z");

/** A Claude account labelled as its profile's organization type and rate-limit tier would be. */
function claude(type: string, tier: string, fiveHourUsed: number, weekUsed: number): UsageReport {
	const limit = (window: "5h" | "7d", label: string, usedFraction: number): UsageLimit => ({
		id: `anthropic:${window}`,
		label,
		scope: { provider: "anthropic", windowId: window, shared: true },
		window: { id: window, label: window },
		amount: { unit: "percent", usedFraction },
		status: "ok",
	});
	return {
		provider: "anthropic",
		fetchedAt: NOW,
		limits: [limit("5h", "Claude 5 Hour", fiveHourUsed), limit("7d", "Claude 7 Day", weekUsed)],
		metadata: {
			email: `${tier}@example.test`,
			subscriptionPlan: claudeProfilePlan({ organization: { organization_type: type, rate_limit_tier: tier } }),
		},
	};
}

describe("buildProviderCards", () => {
	it("pools accounts on different plans by the usage each plan includes on that limit", () => {
		const [card] = buildProviderCards(
			[
				claude("claude_pro", "default_claude_ai", 0.5, 0.95),
				claude("claude_max", "default_claude_max_20x", 0.1, 0.15),
			],
			NOW,
		);
		const used = Object.fromEntries(card!.windows.map(row => [row.label, row.fraction]));
		// Max 20x includes ten times Pro's week. Its five-hour limit has no published size, so that row stays a mean.
		expect(used["Claude 7 Day"]).toBeCloseTo((0.95 + 10 * 0.15) / 11);
		expect(used["Claude 5 Hour"]).toBeCloseTo(0.3);
	});
});
