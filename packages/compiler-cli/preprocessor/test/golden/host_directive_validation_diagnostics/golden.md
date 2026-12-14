# /out/host.ts
```ts
import { Directive } from '@angular/core';
import { LegacyDir, SomeCmp, Tooltip } from './parts';
// @ts-ignore
import * as i0 from '@angular/core';

export class NonStandaloneHost {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NonStandaloneHost, never> =
    function NonStandaloneHost_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || NonStandaloneHost)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    NonStandaloneHost,
    '[non-standalone-host]',
    never,
    {},
    {},
    never,
    never,
    true,
    [{ directive: typeof LegacyDir; inputs: {}; outputs: {} }]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: NonStandaloneHost,
      selectors: [['', 'non-standalone-host', '']],
      features: [i0.ɵɵHostDirectivesFeature([LegacyDir])],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NonStandaloneHost,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[non-standalone-host]',
                // NG2014: host directives must be standalone.
                hostDirectives: [LegacyDir],
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

export class ComponentHost {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ComponentHost, never> = function ComponentHost_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ComponentHost)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    ComponentHost,
    '[component-host]',
    never,
    {},
    {},
    never,
    never,
    true,
    [{ directive: typeof SomeCmp; inputs: {}; outputs: {} }]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: ComponentHost,
      selectors: [['', 'component-host', '']],
      features: [i0.ɵɵHostDirectivesFeature([SomeCmp])],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ComponentHost,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[component-host]',
                // NG2015: a component cannot be a host directive.
                hostDirectives: [SomeCmp],
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

export class BindingHost {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<BindingHost, never> = function BindingHost_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || BindingHost)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    BindingHost,
    '[binding-host]',
    never,
    {},
    {},
    never,
    never,
    true,
    [{ directive: typeof Tooltip; inputs: { 'missing': 'missing' }; outputs: {} }]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: BindingHost,
      selectors: [['', 'binding-host', '']],
      features: [
        i0.ɵɵHostDirectivesFeature([{ directive: Tooltip, inputs: ['missing', 'missing'] }]),
      ],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        BindingHost,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[binding-host]',
                // NG2017: `missing` is not an input of Tooltip; NG2019: `required` must be exposed.
                hostDirectives: [{ directive: Tooltip, inputs: ['missing'] }],
              },
            ],
          },
        ],
        null,
        null,
      );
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