# /out/dir.ts
```ts
import { Directive, Input, input, model, output } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// NG8110: an initializer API called outside of a directive member initializer.
const stray = input(
  'x',
  ...((ngDevMode ? [{ debugName: 'stray' }] : /* istanbul ignore next */ []) as []),
);

export class Dir {
  ok = input(0, ...((ngDevMode ? [{ debugName: 'ok' }] : /* istanbul ignore next */ []) as []));
  collides = input(
    '',
    ...((ngDevMode ? [{ debugName: 'collides' }] : /* istanbul ignore next */ []) as []),
  );
  // NG1050: an initializer API combined with a member decorator.
  decorated = input(
    '',
    ...((ngDevMode ? [{ debugName: 'decorated' }] : /* istanbul ignore next */ []) as []),
  );
  // NG1053: initializer APIs cannot be private.
  private hidden = input(
    '',
    ...((ngDevMode ? [{ debugName: 'hidden' }] : /* istanbul ignore next */ []) as []),
  );
  required = input.required<string>(
    ...((ngDevMode ? [{ debugName: 'required' }] : /* istanbul ignore next */ []) as []),
  );
  // NG8118: a required input has no value yet while fields are initialized.
  early = this.required();
  changed = output<string>();
  value = model(
    0,
    ...((ngDevMode ? [{ debugName: 'value' }] : /* istanbul ignore next */ []) as []),
  );
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Dir, never> = function Dir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Dir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Dir,
    '[dir]',
    never,
    {
      'collides': { 'alias': 'collides'; 'required': false; 'isSignal': true };
      'ok': { 'alias': 'ok'; 'required': false; 'isSignal': true };
      'decorated': { 'alias': 'decorated'; 'required': false; 'isSignal': true };
      'required': { 'alias': 'required'; 'required': true; 'isSignal': true };
      'value': { 'alias': 'value'; 'required': false; 'isSignal': true };
    },
    { 'changed': 'changed'; 'value': 'valueChange' },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Dir,
      selectors: [['', 'dir', '']],
      inputs: {
        collides: [1, 'collides'],
        ok: [1, 'ok'],
        decorated: [1, 'decorated'],
        required: [1, 'required'],
        value: [1, 'value'],
      },
      outputs: { changed: 'changed', value: 'valueChange' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Dir,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[dir]',
                // NG1051: `collides` is declared both here and through `input()`.
                inputs: ['collides'],
              },
            ],
          },
        ],
        null,
        {
          ok: [{ type: i0.Input, args: [{ isSignal: true, alias: 'ok', required: false }] }],
          collides: [
            { type: i0.Input, args: [{ isSignal: true, alias: 'collides', required: false }] },
          ],
          decorated: [
            { type: Input },
            { type: i0.Input, args: [{ isSignal: true, alias: 'decorated', required: false }] },
          ],
          required: [
            { type: i0.Input, args: [{ isSignal: true, alias: 'required', required: true }] },
          ],
          changed: [{ type: i0.Output, args: ['changed'] }],
          value: [
            { type: i0.Input, args: [{ isSignal: true, alias: 'value', required: false }] },
            { type: i0.Output, args: ['valueChange'] },
          ],
        },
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
      "filePath": "/dir.ts",
      "category": "error",
      "code": 8110,
      "messageText": "Unsupported call to the input function. This function can only be called in the initializer of a class member.",
      "span": {
        "start": 165,
        "end": 175
      }
    },
    {
      "filePath": "/dir.ts",
      "category": "error",
      "code": 1051,
      "messageText": "Input \"collides\" is also declared as non-signal in @Directive.",
      "span": {
        "start": 346,
        "end": 367
      }
    },
    {
      "filePath": "/dir.ts",
      "category": "error",
      "code": 1050,
      "messageText": "Using @Input with a signal input is not allowed.",
      "span": {
        "start": 436,
        "end": 444
      }
    },
    {
      "filePath": "/dir.ts",
      "category": "error",
      "code": 1053,
      "messageText": "Cannot use \"input\" on a class member that is declared as private.\n  Update the class field to be either: public, public readonly, protected",
      "span": {
        "start": 536,
        "end": 545
      }
    },
    {
      "filePath": "/dir.ts",
      "category": "error",
      "code": 8118,
      "messageText": "`required` is a required `input` and does not have a value in this context.",
      "span": {
        "start": 673,
        "end": 686
      }
    }
  ]
}

```