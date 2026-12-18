import { formatDuration } from "@oh-my-pi/pi-utils";
import { attach, create, Flag } from "./flags";

/**
 * No API key / credential was available to dispatch a request.
 *
 * The default message preserves the historical `"No API key for provider: X"`
 * wording, which {@link Flag.AuthFailed}'s regex (`no api key`) keys off — but
 * the flag is also attached structurally so classification never depends on the
 * exact phrasing.
 */
export class MissingApiKeyError extends Error {
	readonly provider: string | undefined;

	constructor(provider?: string, message?: string) {
		super(message ?? (provider ? `No API key for provider: ${provider}` : "No API key available"));
		this.name = "MissingApiKeyError";
		this.provider = provider;
		attach(this, create(Flag.AuthFailed));
	}
}

/** The provider is turned off in its auth rules (`disabled "<reason>"`), so nothing may call it. */
export class ProviderDisabledError extends MissingApiKeyError {
	readonly reason: string;

	constructor(provider: string, reason: string) {
		super(provider, `${provider} is turned off: ${reason}`);
		this.name = "ProviderDisabledError";
		this.reason = reason;
	}
}

/**
 * Why an account's credit policy withheld it from a request:
 * - `never`: included usage is spent and `overage` is `"never"`
 * - `unasked`: `overage` is `"ask"` and the request had no way to ask
 * - `declined`: `overage` is `"ask"` and the user declined
 * - `floor`: the credit balance is not above `creditFloor`, or was not reported
 * - `unknown`: no usage report says whether included usage is left
 */
export type CreditSpendWithholdReason = "never" | "unasked" | "declined" | "floor" | "unknown";

/** One account a credit policy withheld. */
export interface CreditSpendWithheldAccount {
	account: string;
	reason: CreditSpendWithholdReason;
	balance?: string | null;
	creditFloor?: number;
}

function describeWithheldAccount(withheld: CreditSpendWithheldAccount): string {
	switch (withheld.reason) {
		case "never":
			return `${withheld.account} has spent its included usage and its overage policy is "never"`;
		case "unasked":
			return `${withheld.account} has spent its included usage and its overage policy is "ask", but this request cannot ask`;
		case "declined":
			return `${withheld.account} has spent its included usage and spending credits was declined`;
		case "floor":
			return `${withheld.account} has spent its included usage and its credit balance (${withheld.balance ?? "not reported"}) is not above its creditFloor of ${withheld.creditFloor}`;
		case "unknown":
			return `${withheld.account} has no usage report saying whether included usage is left`;
	}
}

/**
 * No OAuth account could take a request without spending purchased credits its
 * `auth.accountPolicies` entry does not allow. Raised before anything is sent.
 */
export class CreditSpendDeniedError extends MissingApiKeyError {
	readonly accounts: readonly CreditSpendWithheldAccount[];
	/** Earliest reported reset of a withheld account's included usage (epoch ms). */
	readonly includedResetsAt: number | undefined;

	constructor(provider: string, accounts: readonly CreditSpendWithheldAccount[], includedResetsAt?: number) {
		const reset =
			includedResetsAt === undefined
				? ""
				: ` Included usage resets in ${formatDuration(Math.max(0, includedResetsAt - Date.now()))}.`;
		super(
			provider,
			`No ${provider} account can take this request without spending purchased credits: ${accounts.map(describeWithheldAccount).join("; ")}. Nothing was sent.${reset}`,
		);
		this.name = "CreditSpendDeniedError";
		this.accounts = accounts;
		this.includedResetsAt = includedResetsAt;
	}
}

/**
 * Every usable OAuth credential for a provider failed to refresh with a
 * retryable error (network blip, timeout, 5xx). The stored credentials are
 * intact, so this is classified transient: retrying the request can succeed,
 * unlike {@link MissingApiKeyError}. The refresh failure is kept as `cause`.
 */
export class OAuthRefreshUnavailableError extends Error {
	readonly provider: string;

	constructor(provider: string, cause: unknown) {
		super(
			`OAuth token refresh failed for provider ${provider}: ${cause instanceof Error ? cause.message : String(cause)}`,
			{ cause },
		);
		this.name = "OAuthRefreshUnavailableError";
		this.provider = provider;
		attach(this, create(Flag.Transient));
	}
}

/** A user-facing login flow required an `onPrompt` callback that was not supplied. */
export class OnPromptRequiredError extends Error {
	constructor(providerLabel: string) {
		super(`${providerLabel} login requires onPrompt callback`);
		this.name = "OnPromptRequiredError";
	}
}

/** An interactive login asked for an API key but the user supplied an empty value. */
export class ApiKeyRequiredError extends Error {
	constructor(message = "API key is required") {
		super(message);
		this.name = "ApiKeyRequiredError";
	}
}

/**
 * A user cancelled an interactive login / device flow. Classified as an abort
 * so it is never surfaced as a retryable transient failure.
 */
export class LoginCancelledError extends Error {
	constructor(message = "Login cancelled") {
		super(message);
		this.name = "LoginCancelledError";
		attach(this, create(Flag.Abort));
	}
}
