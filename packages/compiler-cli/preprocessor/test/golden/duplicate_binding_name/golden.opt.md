# /out/dirs.ts
```ts
import { Directive, EventEmitter, Input, Output, input, model } from '@angular/core';
import { ALIAS } from './alias';
// @ts-ignore
import * as i0 from '@angular/core';

// NG1054: two decorator inputs share the public name 'v'.
export class DuplicateInputs {
  a = '';
  b = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DuplicateInputs, never> = function DuplicateInputs_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DuplicateInputs)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DuplicateInputs,
    '[inputs]',
    never,
    { 'a': { 'alias': 'v'; 'required': false }; 'b': { 'alias': 'v'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: DuplicateInputs,
      selectors: [['', 'inputs', '']],
      inputs: { a: [0, 'v', 'a'], b: [0, 'v', 'b'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DuplicateInputs,
        [{ type: Directive, args: [{ selector: '[inputs]' }] }],
        null,
        { a: [{ type: Input, args: ['v'] }], b: [{ type: Input, args: ['v'] }] },
      );
  }
}

// NG1054: a `model()` binds the `xChange` output an `@Output()` also binds.
export class DuplicateOutputs {
  x = model(0, ...((ngDevMode ? [{ debugName: 'x' }] : /* istanbul ignore next */ []) as []));
  xChange = new EventEmitter<number>();
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DuplicateOutputs, never> = function DuplicateOutputs_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DuplicateOutputs)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DuplicateOutputs,
    '[outputs]',
    never,
    { 'x': { 'alias': 'x'; 'required': false; 'isSignal': true } },
    { 'x': 'xChange'; 'xChange': 'xChange' },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: DuplicateOutputs,
      selectors: [['', 'outputs', '']],
      inputs: { x: [1, 'x'] },
      outputs: { x: 'xChange', xChange: 'xChange' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DuplicateOutputs,
        [{ type: Directive, args: [{ selector: '[outputs]' }] }],
        null,
        {
          x: [
            { type: i0.Input, args: [{ isSignal: true, alias: 'x', required: false }] },
            { type: i0.Output, args: ['xChange'] },
          ],
          xChange: [{ type: Output }],
        },
      );
  }
}

// NG1054: a signal input aliased to the name of a decorator input.
export class DuplicateSignalInput {
  value = '';
  other = input('', {
    ...(ngDevMode ? { debugName: 'other' } : /* istanbul ignore next */ {}),
    alias: 'value',
  });
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DuplicateSignalInput, never> =
    function DuplicateSignalInput_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || DuplicateSignalInput)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DuplicateSignalInput,
    '[signal]',
    never,
    {
      'value': { 'alias': 'value'; 'required': false };
      'other': { 'alias': 'value'; 'required': false; 'isSignal': true };
    },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: DuplicateSignalInput,
      selectors: [['', 'signal', '']],
      inputs: { value: 'value', other: [1, 'value', 'other'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DuplicateSignalInput,
        [{ type: Directive, args: [{ selector: '[signal]' }] }],
        null,
        {
          value: [{ type: Input }],
          other: [{ type: i0.Input, args: [{ isSignal: true, alias: 'value', required: false }] }],
        },
      );
  }
}

// NG1054: an alias read from another file.
export class DuplicateImportedAlias {
  v = '';
  w = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DuplicateImportedAlias, never> =
    function DuplicateImportedAlias_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || DuplicateImportedAlias)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DuplicateImportedAlias,
    '[imported]',
    never,
    { 'v': { 'alias': 'v'; 'required': false }; 'w': { 'alias': 'v'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: DuplicateImportedAlias,
      selectors: [['', 'imported', '']],
      inputs: { v: 'v', w: [0, 'v', 'w'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DuplicateImportedAlias,
        [{ type: Directive, args: [{ selector: '[imported]' }] }],
        null,
        { v: [{ type: Input }], w: [{ type: Input, args: [ALIAS] }] },
      );
  }
}

// No error: an `inputs` metadata entry is not a member declaration.
export class MetadataEntry {
  c = '';
  e = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MetadataEntry, never> = function MetadataEntry_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MetadataEntry)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    MetadataEntry,
    '[metadata]',
    never,
    { 'c': { 'alias': 'd'; 'required': false }; 'e': { 'alias': 'd'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: MetadataEntry,
      selectors: [['', 'metadata', '']],
      inputs: { c: [0, 'd', 'c'], e: [0, 'd', 'e'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MetadataEntry,
        [{ type: Directive, args: [{ selector: '[metadata]', inputs: ['c: d'] }] }],
        null,
        { e: [{ type: Input, args: ['d'] }] },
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
      "filePath": "/dirs.ts",
      "category": "error",
      "code": 1054,
      "messageText": "Input 'v' is bound to both 'a' and 'b'.",
      "span": {
        "start": 265,
        "end": 284
      },
      "relatedInformation": [
        {
          "filePath": "/dirs.ts",
          "span": {
            "start": 243,
            "end": 262
          },
          "messageText": "The first binding is declared here."
        }
      ]
    },
    {
      "filePath": "/dirs.ts",
      "category": "error",
      "code": 1054,
      "messageText": "Output 'xChange' is bound to both 'x' and 'xChange'.",
      "span": {
        "start": 451,
        "end": 498
      },
      "relatedInformation": [
        {
          "filePath": "/dirs.ts",
          "span": {
            "start": 435,
            "end": 448
          },
          "messageText": "The first binding is declared here."
        }
      ]
    },
    {
      "filePath": "/dirs.ts",
      "category": "error",
      "code": 1054,
      "messageText": "Input 'value' is bound to both 'value' and 'other'.",
      "span": {
        "start": 666,
        "end": 702
      },
      "relatedInformation": [
        {
          "filePath": "/dirs.ts",
          "span": {
            "start": 643,
            "end": 663
          },
          "messageText": "The first binding is declared here."
        }
      ]
    },
    {
      "filePath": "/dirs.ts",
      "category": "error",
      "code": 1054,
      "messageText": "Input 'v' is bound to both 'v' and 'w'.",
      "span": {
        "start": 846,
        "end": 867
      },
      "relatedInformation": [
        {
          "filePath": "/dirs.ts",
          "span": {
            "start": 827,
            "end": 843
          },
          "messageText": "The first binding is declared here."
        }
      ]
    }
  ]
}

```