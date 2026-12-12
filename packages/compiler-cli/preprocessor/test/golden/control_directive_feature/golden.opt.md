# /out/control.ngtypecheck.ts
```ts
/**
 * TCB for /control.ts
 * @generated
 */

import * as i0 from './control';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ControlCmp) {
  if (true) {
  }
}

```

# /out/control.ts
```ts
import {
  Component,
  Directive,
  OnChanges,
  ɵControlDirectiveHost as ControlDirectiveHost,
} from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// A control directive that names a pass-through input in its `ɵngControlCreate` parameter
// type: ngtsc emits `ɵɵControlFeature('value')`.
export class PassThroughControl {
  ɵngControlCreate(host: ControlDirectiveHost<'value'>): void {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<PassThroughControl, never> =
    function PassThroughControl_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || PassThroughControl)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    PassThroughControl,
    '[passThroughControl]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: PassThroughControl,
      selectors: [['', 'passThroughControl', '']],
      features: [i0.ɵɵControlFeature('value')],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        PassThroughControl,
        [{ type: Directive, args: [{ selector: '[passThroughControl]' }] }],
        null,
        null,
      );
  }
}

// No type argument on the host parameter: `ɵɵControlFeature(null)`. The feature comes after
// `ɵɵNgOnChangesFeature`, as in upstream `addFeatures`.
export class PlainControl implements OnChanges {
  ngOnChanges(): void {}
  ɵngControlCreate(host: ControlDirectiveHost): void {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<PlainControl, never> = function PlainControl_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || PlainControl)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    PlainControl,
    '[plainControl]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: PlainControl,
      selectors: [['', 'plainControl', '']],
      features: [i0.ɵɵNgOnChangesFeature, i0.ɵɵControlFeature(null)],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        PlainControl,
        [{ type: Directive, args: [{ selector: '[plainControl]' }] }],
        null,
        null,
      );
  }
}

// No parameter at all: still a control directive, with no pass-through input.
export class ControlCmp {
  ɵngControlCreate(): void {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ControlCmp, never> = function ControlCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ControlCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ControlCmp,
    'control-cmp',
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
      type: ControlCmp,
      selectors: [['control-cmp']],
      features: [i0.ɵɵControlFeature(null)],
      decls: 1,
      vars: 0,
      template: function ControlCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'input');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ControlCmp,
        [{ type: Component, args: [{ selector: 'control-cmp', template: '<input>' }] }],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(ControlCmp, {
      className: 'ControlCmp',
      filePath: 'control.ts',
      lineNumber: 20,
    });
})();

// A static `ɵngControlCreate` does not make a control directive.
export class StaticControl {
  static ɵngControlCreate(): void {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<StaticControl, never> = function StaticControl_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || StaticControl)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    StaticControl,
    '[staticControl]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: StaticControl,
      selectors: [['', 'staticControl', '']],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        StaticControl,
        [{ type: Directive, args: [{ selector: '[staticControl]' }] }],
        null,
        null,
      );
  }
}

```