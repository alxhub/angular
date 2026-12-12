# /out/parts.ngtypecheck.ts
```ts
/**
 * TCB for /parts.ts
 * @generated
 */

import * as i0 from './parts';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.SomeCmp) {
  if (true) {
  }
}

```

# /out/parts.ts
```ts
import { Component, Directive, input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class LegacyDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LegacyDir, never> = function LegacyDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LegacyDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    LegacyDir,
    '[legacy]',
    never,
    {},
    {},
    never,
    never,
    false,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: LegacyDir,
      selectors: [['', 'legacy', '']],
      standalone: false,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LegacyDir,
        [{ type: Directive, args: [{ selector: '[legacy]', standalone: false }] }],
        null,
        null,
      );
  }
}

export class SomeCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SomeCmp, never> = function SomeCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || SomeCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<SomeCmp, 'cmp', never, {}, {}, never, never, true, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: SomeCmp,
      selectors: [['cmp']],
      decls: 0,
      vars: 0,
      template: function SomeCmp_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SomeCmp,
        [{ type: Component, args: [{ selector: 'cmp', template: '' }] }],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(SomeCmp, { className: 'SomeCmp', filePath: 'parts.ts', lineNumber: 7 });
})();

export class Tooltip {
  message = input(
    '',
    ...((ngDevMode ? [{ debugName: 'message' }] : /* istanbul ignore next */ []) as []),
  );
  required = input.required<string>(
    ...((ngDevMode ? [{ debugName: 'required' }] : /* istanbul ignore next */ []) as []),
  );
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Tooltip, never> = function Tooltip_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Tooltip)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Tooltip,
    never,
    never,
    {
      'message': { 'alias': 'message'; 'required': false; 'isSignal': true };
      'required': { 'alias': 'required'; 'required': true; 'isSignal': true };
    },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Tooltip,
      inputs: { message: [1, 'message'], required: [1, 'required'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(Tooltip, [{ type: Directive, args: [{}] }], null, {
        message: [
          { type: i0.Input, args: [{ isSignal: true, alias: 'message', required: false }] },
        ],
        required: [
          { type: i0.Input, args: [{ isSignal: true, alias: 'required', required: true }] },
        ],
      });
  }
}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 2014,
      "messageText": "Host directive LegacyDir must be standalone",
      "span": {
        "start": 213,
        "end": 222
      }
    },
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 2015,
      "messageText": "Host directive SomeCmp cannot be a component",
      "span": {
        "start": 380,
        "end": 387
      }
    },
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 2017,
      "messageText": "Directive Tooltip does not have an input with a public name of missing.",
      "span": {
        "start": 585,
        "end": 592
      }
    },
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 2019,
      "messageText": "Required input 'required' from host directive Tooltip must be exposed.",
      "span": {
        "start": 585,
        "end": 592
      }
    }
  ]
}

```