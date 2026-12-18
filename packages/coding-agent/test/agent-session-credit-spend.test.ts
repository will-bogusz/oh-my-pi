import { afterEach, expect, it, vi } from "bun:test";
import { Agent } from "@oh-my-pi/pi-agent-core";
import type { CreditSpendRequest } from "@oh-my-pi/pi-ai";
import { getBundledModel } from "@oh-my-pi/pi-catalog/models";
import { ModelRegistry } from "@oh-my-pi/pi-coding-agent/config/model-registry";
import { Settings } from "@oh-my-pi/pi-coding-agent/config/settings";
import { ExtensionRuntime } from "@oh-my-pi/pi-coding-agent/extensibility/extensions/loader";
import { ExtensionRunner } from "@oh-my-pi/pi-coding-agent/extensibility/extensions/runner";
import { AgentSession } from "@oh-my-pi/pi-coding-agent/session/agent-session";
import { AuthStorage } from "@oh-my-pi/pi-coding-agent/session/auth-storage";
import { SessionManager } from "@oh-my-pi/pi-coding-agent/session/session-manager";
import { TempDir } from "@oh-my-pi/pi-utils";

const request: CreditSpendRequest = { provider: "openai-codex", account: "a@example.com", balance: "120.5" };

afterEach(() => {
	vi.restoreAllMocks();
});

async function createSession(dir: TempDir) {
	const authStorage = await AuthStorage.create(":memory:");
	const modelRegistry = new ModelRegistry(authStorage);
	const sessionManager = SessionManager.inMemory();
	const extensionRunner = new ExtensionRunner([], new ExtensionRuntime(), dir.path(), sessionManager, modelRegistry);
	vi.spyOn(extensionRunner, "hasUI").mockReturnValue(true);
	const select = vi.spyOn(extensionRunner.getUIContext(), "select");
	const model = getBundledModel("anthropic", "claude-sonnet-4-5");
	if (!model) throw new Error("Expected claude-sonnet-4-5 model to exist");
	const session = new AgentSession({
		agent: new Agent({ getApiKey: () => "test-key", initialState: { model, systemPrompt: ["Test"], tools: [] } }),
		sessionManager,
		settings: Settings.isolated({ "compaction.enabled": false }),
		modelRegistry,
		extensionRunner,
	});
	return { session, select, authStorage };
}

it("asks once for concurrent requests, keeps an approval for the session, and asks again after a decline", async () => {
	using dir = TempDir.createSync("omp-credit-spend-");
	const { session, select, authStorage } = await createSession(dir);
	await using _cleanup = {
		[Symbol.asyncDispose]: async () => {
			await session.dispose();
			authStorage.close();
		},
	};
	const approve = session.creditSpendApprover();
	if (!approve) throw new Error("expected a prompting session");
	select.mockResolvedValueOnce("Don't spend credits");
	expect(await Promise.all([approve(request), approve(request)])).toEqual([false, false]);
	expect(select).toHaveBeenCalledTimes(1);

	select.mockResolvedValueOnce("Spend credits");
	expect(await approve(request)).toBe(true);
	expect(await approve(request)).toBe(true);
	expect(select).toHaveBeenCalledTimes(2);
	expect(select.mock.calls[1]?.[0]).toContain("a@example.com");

	// The approval belonged to the session it was given in.
	await session.newSession();
	select.mockResolvedValueOnce("Don't spend credits");
	expect(await approve(request)).toBe(false);
	expect(select).toHaveBeenCalledTimes(3);
});
