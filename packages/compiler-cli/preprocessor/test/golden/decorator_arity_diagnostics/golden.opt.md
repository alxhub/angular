# /out/decorated.ngtypecheck.ts
```ts
/**
 * TCB for /decorated.ts
 * @generated
 */

import * as i0 from './decorated';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.NotLiteral) {
  if (true) {
  }
}

```

# /out/decorated.ts
```ts
import { Component, Directive, Input, Pipe } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const CONFIG = makeConfig();
declare function makeConfig(): { selector: string };

// NG1002: @Directive takes at most one argument.
export class TooManyArgs {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TooManyArgs, never> = function TooManyArgs_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TooManyArgs)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    TooManyArgs,
    '[a]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: TooManyArgs, selectors: [['', 'a', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TooManyArgs,
        [{ type: Directive, args: [{ selector: '[a]' }] }],
        null,
        null,
      );
  }
}

// NG1001: the decorator argument must be an object literal.
export class NotLiteral {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NotLiteral, never> = function NotLiteral_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NotLiteral)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NotLiteral,
    'ng-component',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: NotLiteral,
      selectors: [['ng-component']],
      decls: 0,
      vars: 0,
      template: function NotLiteral_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(NotLiteral, [{ type: Component }], null, null);
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(NotLiteral, {
      className: 'NotLiteral',
      filePath: 'decorated.ts',
      lineNumber: 12,
    });
})();

// NG1003: the decorator must be called.
export class NotCalled {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NotCalled, never> = function NotCalled_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NotCalled)();
  };
  // @ts-ignore
  static ɵpipe: i0.ɵɵPipeDeclaration<NotCalled, null, true> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefinePipe({ name: 'NotCalled', type: NotCalled, pure: true });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(NotCalled, [{ type: Pipe }], null, null);
  }
}

// NG1006: two Angular class decorators on the same class.
@Directive({ selector: '[b]' })
@Component({ selector: 'b', template: '' })
export class Collision {}

export class StaticInput {
  // NG1100: member decorators are not allowed on static members.
  static value = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<StaticInput, never> = function StaticInput_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || StaticInput)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    StaticInput,
    '[c]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: StaticInput, selectors: [['', 'c', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        StaticInput,
        [{ type: Directive, args: [{ selector: '[c]' }] }],
        null,
        null,
      );
  }
}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/decorated.ts",
      "category": "error",
      "code": 1002,
      "messageText": "Incorrect number of arguments to @Directive decorator",
      "span": {
        "start": 197,
        "end": 237
      }
    },
    {
      "filePath": "/decorated.ts",
      "category": "error",
      "code": 1001,
      "messageText": "@Component argument must be an object literal. Find more at https://next.angular.dev/errors/NG1001",
      "span": {
        "start": 339,
        "end": 345
      }
    },
    {
      "filePath": "/decorated.ts",
      "category": "error",
      "code": 1003,
      "messageText": "@Pipe must be called",
      "span": {
        "start": 423,
        "end": 428
      }
    },
    {
      "filePath": "/decorated.ts",
      "category": "error",
      "code": 1006,
      "messageText": "Two incompatible decorators on class",
      "span": {
        "start": 515,
        "end": 612
      }
    },
    {
      "filePath": "/decorated.ts",
      "category": "error",
      "code": 1100,
      "messageText": "Input \"value\" is incorrectly declared as static member of \"StaticInput\".",
      "span": {
        "start": 739,
        "end": 766
      }
    }
  ]
}

```