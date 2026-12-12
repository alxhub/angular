/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

/**
 * @fileoverview
 * Self-contained Trusted Types helper for `@angular/compiler/jit`.
 * Uses the `angular#unsafe-jit` Trusted Types policy when available and falls back to plain
 * strings otherwise.
 * @security All use of this module is security-sensitive and should go through
 * security review.
 */

export declare interface TrustedScript {
  __brand__: 'TrustedScript';
}

export declare interface TrustedTypePolicyFactory {
  createPolicy(
    policyName: string,
    policyOptions: {
      createScript?: (input: string) => string;
    },
  ): TrustedTypePolicy;
}

export declare interface TrustedTypePolicy {
  createScript(input: string): TrustedScript;
}

let policy: TrustedTypePolicy | null | undefined;

function getPolicy(): TrustedTypePolicy | null {
  if (policy === undefined) {
    const trustedTypes = (globalThis as Record<string, unknown>)['trustedTypes'] as
      | TrustedTypePolicyFactory
      | undefined;
    policy = null;

    if (trustedTypes) {
      try {
        policy = trustedTypes.createPolicy('angular#unsafe-jit', {
          createScript: (s: string) => s,
        });
      } catch {
        // Ignore if policy is already registered.
      }
    }
  }
  return policy;
}

function trustedScriptFromString(script: string): TrustedScript | string {
  return getPolicy()?.createScript(script) || script;
}

const PARAM_NAME_PATTERN = /^[A-Za-z_$][\w$]*$/;

/**
 * Unsafely call the Function constructor with the given string arguments, promoting the body
 * through the `angular#unsafe-jit` Trusted Types policy when Trusted Types are enforced.
 */
export function newTrustedFunctionForJIT(...args: string[]): Function {
  const g = globalThis as Record<string, unknown>;
  if (!g['trustedTypes']) {
    return new Function(...args);
  }

  const fnBody = args[args.length - 1];
  const fnParams = args.slice(0, -1);

  for (const param of fnParams) {
    if (!PARAM_NAME_PATTERN.test(param)) {
      throw new Error(`newTrustedFunctionForJIT: invalid parameter name "${param}"`);
    }
  }

  const body = `(function anonymous(${fnParams.join(',')}
) { ${fnBody}
})`;

  const fn = (g['eval'] as (script: string) => Function)(trustedScriptFromString(body) as string);
  if (fn.bind === undefined) {
    return new Function(...args);
  }

  fn.toString = () => body;
  return fn.bind(globalThis);
}
