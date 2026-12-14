# /out/bound-directive.ts
```ts
// The directive of `cross-file.ts`: its bound references a type this file does not export.
import { Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

interface Labelled {
  label: string;
}

export class LabelDirective<T extends Labelled> {
  labelled!: T;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LabelDirective<any>, never> =
    function LabelDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || LabelDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    LabelDirective<any>,
    '[labelDir]',
    never,
    { 'labelled': { 'alias': 'labelled'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: LabelDirective,
      selectors: [['', 'labelDir', '']],
      inputs: { labelled: 'labelled' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LabelDirective,
        [{ type: Directive, args: [{ selector: '[labelDir]', standalone: true }] }],
        null,
        { labelled: [{ type: Input }] },
      );
  }
}

```

# /out/cross-file.ngtypecheck.ts
```ts
/**
 * TCB for /cross-file.ts
 * @generated
 */

import * as i0 from './cross-file';
import * as i1 from './bound-directive';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.CrossFileComponent) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*366,397*/ = null! as i1.LabelDirective<any>; /*T:VAE*/
    _t1.labelled /*379,387*/ = this.thing /*390,395*/ /*390,395*/ /*378,396*/;
  }
}

```

# /out/cross-file.ts
```ts
// A component using a generic directive of another file whose bound is not exported there: no
// type constructor can be written in this file's type-checking code.
import { Component } from '@angular/core';
import { LabelDirective } from './bound-directive';
// @ts-ignore
import * as i0 from '@angular/core';

export class CrossFileComponent {
  thing = { label: 'l', extra: true };
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<CrossFileComponent, never> =
    function CrossFileComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || CrossFileComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    CrossFileComponent,
    'app-cross-file',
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
      type: CrossFileComponent,
      selectors: [['app-cross-file']],
      decls: 1,
      vars: 1,
      consts: [['labelDir', '', 3, 'labelled']],
      template: function CrossFileComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'b', 0);
        }
        if (rf & 2) {
          i0.ɵɵproperty('labelled', ctx.thing);
        }
      },
      dependencies: [LabelDirective],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        CrossFileComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-cross-file',
                standalone: true,
                imports: [LabelDirective],
                template: `<b labelDir [labelled]="thing"></b>`,
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(CrossFileComponent, {
      className: 'CrossFileComponent',
      filePath: 'cross-file.ts',
      lineNumber: 12,
    });
})();

```

# /out/local-bound.ngtypecheck.ts
```ts
/**
 * TCB for /local-bound.ts
 * @generated
 */

// A generic directive whose bound references a type the file does not export, used by a
// component of the same file: the type constructor can only be written where `Shape` is in scope.
import { Component, Directive, Input } from '@angular/core';

interface Shape {
  id: number;
}

@Directive({ selector: '[shapeDir]', standalone: true })
export class ShapeDirective<T extends Shape> {
  @Input() shape!: T;
  @Input() fallback: T | null = null;
}

@Component({
  selector: 'app-local-bound',
  standalone: true,
  imports: [ShapeDirective],
  template: `<div shapeDir [shape]="item"></div>
    <div shapeDir [shape]="item" [fallback]="null"></div>`,
})
export class LocalBoundComponent {
  item = { id: 1, label: 'one' };
}

/*tcb1*/
function _tcb1(this: LocalBoundComponent) {
  if (true) {
    const _ctor1: <T extends Shape = any>(
      init: Pick<ShapeDirective<T>, 'shape' | 'fallback'>,
    ) => ShapeDirective<T> = null!;
    var _t1 /*T:DIR:0*/ /*558,587*/ = _ctor1({
      'shape': this.item /*581,585*/ /*581,585*/ /*572,586*/,
      'fallback': 0 as any,
    }); /*D:ignore*/
    _t1.shape /*573,578*/ = this.item /*581,585*/ /*581,585*/ /*572,586*/;
    var _t2 /*T:DIR:0*/ /*594,641*/ = _ctor1({
      'shape': this.item /*617,621*/ /*617,621*/ /*608,622*/,
      'fallback': null /*635,639*/ /*623,640*/,
    }); /*D:ignore*/
    _t2.shape /*609,614*/ = this.item /*617,621*/ /*617,621*/ /*608,622*/;
    _t2.fallback /*624,632*/ = null /*635,639*/ /*623,640*/;
  }
}

```

# /out/local-bound.ts
```ts
// A generic directive whose bound references a type the file does not export, used by a
// component of the same file: the type constructor can only be written where `Shape` is in scope.
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

interface Shape {
  id: number;
}

export class ShapeDirective<T extends Shape> {
  shape!: T;
  fallback: T | null = null;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ShapeDirective<any>, never> =
    function ShapeDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ShapeDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    ShapeDirective<any>,
    '[shapeDir]',
    never,
    {
      'shape': { 'alias': 'shape'; 'required': false };
      'fallback': { 'alias': 'fallback'; 'required': false };
    },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: ShapeDirective,
      selectors: [['', 'shapeDir', '']],
      inputs: { shape: 'shape', fallback: 'fallback' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ShapeDirective,
        [{ type: Directive, args: [{ selector: '[shapeDir]', standalone: true }] }],
        null,
        { shape: [{ type: Input }], fallback: [{ type: Input }] },
      );
  }
}

export class LocalBoundComponent {
  item = { id: 1, label: 'one' };
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LocalBoundComponent, never> =
    function LocalBoundComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || LocalBoundComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    LocalBoundComponent,
    'app-local-bound',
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
      type: LocalBoundComponent,
      selectors: [['app-local-bound']],
      decls: 2,
      vars: 3,
      consts: [
        ['shapeDir', '', 3, 'shape'],
        ['shapeDir', '', 3, 'shape', 'fallback'],
      ],
      template: function LocalBoundComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'div', 0)(1, 'div', 1);
        }
        if (rf & 2) {
          i0.ɵɵproperty('shape', ctx.item);
          i0.ɵɵadvance();
          i0.ɵɵproperty('shape', ctx.item)('fallback', null);
        }
      },
      dependencies: [ShapeDirective],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LocalBoundComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-local-bound',
                standalone: true,
                imports: [ShapeDirective],
                template: `<div shapeDir [shape]="item"></div>
<div shapeDir [shape]="item" [fallback]="null"></div>`,
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(LocalBoundComponent, {
      className: 'LocalBoundComponent',
      filePath: 'local-bound.ts',
      lineNumber: 22,
    });
})();

```

# /out/local-default.ngtypecheck.ts
```ts
/**
 * TCB for /local-default.ts
 * @generated
 */

import * as i0 from '@angular/core';

// Bounds and defaults that reference local types, and a signal input.
import { Component, Directive, input } from '@angular/core';

type Fallback = { label: string };
interface Keyed {
  key: string;
}

@Directive({ selector: '[keyedDir]', standalone: true })
export class KeyedDirective<T extends Keyed = Keyed & Fallback, U = Fallback> {
  value = input.required<T>();
  extra = input<U>();
}

@Component({
  selector: 'app-local-default',
  standalone: true,
  imports: [KeyedDirective],
  template: `<span keyedDir [value]="entry" [extra]="{ label: 'x' }"></span>`,
})
export class LocalDefaultComponent {
  entry = { key: 'k', size: 2 };
}

/*tcb1*/
function _tcb1(this: LocalDefaultComponent) {
  if (true) {
    const _ctor1: <T extends Keyed = Keyed & Fallback, U = Fallback>(
      init: i0.ɵUnwrapDirectiveSignalInputs<KeyedDirective<T, U>, 'value' | 'extra'>,
    ) => KeyedDirective<T, U> = null!;
    var _t1 /*T:DIR:0*/ /*505,561*/ = _ctor1({
      'value': this.entry /*529,534*/ /*529,534*/ /*520,535*/,
      'extra': { 'label' /*547,552*/: 'x' /*554,557*/ } /*545,559*/ /*536,560*/,
    }); /*D:ignore*/
    _t1.value[i0.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] /*521,526*/ =
      this.entry /*529,534*/ /*529,534*/ /*520,535*/;
    _t1.extra[i0.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] /*537,542*/ = {
      'label' /*547,552*/: 'x' /*554,557*/,
    } /*545,559*/ /*536,560*/;
  }
}

```

# /out/local-default.ts
```ts
// Bounds and defaults that reference local types, and a signal input.
import { Component, Directive, input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (): any => ({ label: 'x' });

type Fallback = { label: string };
interface Keyed {
  key: string;
}

export class KeyedDirective<T extends Keyed = Keyed & Fallback, U = Fallback> {
  value = input.required<T>(
    ...((ngDevMode ? [{ debugName: 'value' }] : /* istanbul ignore next */ []) as []),
  );
  extra = input<U>(
    ...((ngDevMode ? [undefined, { debugName: 'extra' }] : /* istanbul ignore next */ []) as []),
  );
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<KeyedDirective<any, any>, never> =
    function KeyedDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || KeyedDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    KeyedDirective<any, any>,
    '[keyedDir]',
    never,
    {
      'value': { 'alias': 'value'; 'required': true; 'isSignal': true };
      'extra': { 'alias': 'extra'; 'required': false; 'isSignal': true };
    },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: KeyedDirective,
      selectors: [['', 'keyedDir', '']],
      inputs: { value: [1, 'value'], extra: [1, 'extra'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        KeyedDirective,
        [{ type: Directive, args: [{ selector: '[keyedDir]', standalone: true }] }],
        null,
        {
          value: [{ type: i0.Input, args: [{ isSignal: true, alias: 'value', required: true }] }],
          extra: [{ type: i0.Input, args: [{ isSignal: true, alias: 'extra', required: false }] }],
        },
      );
  }
}

export class LocalDefaultComponent {
  entry = { key: 'k', size: 2 };
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LocalDefaultComponent, never> =
    function LocalDefaultComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || LocalDefaultComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    LocalDefaultComponent,
    'app-local-default',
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
      type: LocalDefaultComponent,
      selectors: [['app-local-default']],
      decls: 1,
      vars: 3,
      consts: [['keyedDir', '', 3, 'value', 'extra']],
      template: function LocalDefaultComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'span', 0);
        }
        if (rf & 2) {
          i0.ɵɵproperty('value', ctx.entry)('extra', i0.ɵɵpureFunction0(2, _c0));
        }
      },
      dependencies: [KeyedDirective],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LocalDefaultComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-local-default',
                standalone: true,
                imports: [KeyedDirective],
                template: `<span keyedDir [value]="entry" [extra]="{ label: 'x' }"></span>`,
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(LocalDefaultComponent, {
      className: 'LocalDefaultComponent',
      filePath: 'local-default.ts',
      lineNumber: 21,
    });
})();

```

# /out/unexported-directive.ngtypecheck.ts
```ts
/**
 * TCB for /unexported-directive.ts
 * @generated
 */

// A generic directive the file does not export at all.
import { Component, Directive, Input } from '@angular/core';

@Directive({ selector: '[pickDir]', standalone: true })
class PickDirective<T extends string> {
  @Input() pick!: T;
}

@Component({
  selector: 'app-unexported-directive',
  standalone: true,
  imports: [PickDirective],
  template: `<p pickDir pick="left"></p>`,
})
export class UnexportedDirectiveComponent {}

/*tcb1*/
function _tcb1(this: UnexportedDirectiveComponent) {
  if (true) {
    const _ctor1: <T extends string = any>(
      init: Pick<PickDirective<T>, 'pick'>,
    ) => PickDirective<T> = null!;
    var _t1 /*T:DIR:0*/ /*352,375*/ = _ctor1({ 'pick': 'left' /*363,374*/ }); /*D:ignore*/
    _t1.pick /*363,367*/ = 'left' /*363,374*/;
  }
}

```

# /out/unexported-directive.ts
```ts
// A generic directive the file does not export at all.
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

class PickDirective<T extends string> {
  pick!: T;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<PickDirective<any>, never> = function PickDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || PickDirective)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    PickDirective<any>,
    '[pickDir]',
    never,
    { 'pick': { 'alias': 'pick'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: PickDirective,
      selectors: [['', 'pickDir', '']],
      inputs: { pick: 'pick' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        PickDirective,
        [{ type: Directive, args: [{ selector: '[pickDir]', standalone: true }] }],
        null,
        { pick: [{ type: Input }] },
      );
  }
}

export class UnexportedDirectiveComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UnexportedDirectiveComponent, never> =
    function UnexportedDirectiveComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || UnexportedDirectiveComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    UnexportedDirectiveComponent,
    'app-unexported-directive',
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
      type: UnexportedDirectiveComponent,
      selectors: [['app-unexported-directive']],
      decls: 1,
      vars: 0,
      consts: [['pickDir', '', 'pick', 'left']],
      template: function UnexportedDirectiveComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'p', 0);
        }
      },
      dependencies: [PickDirective],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UnexportedDirectiveComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-unexported-directive',
                standalone: true,
                imports: [PickDirective],
                template: `<p pickDir pick="left"></p>`,
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(UnexportedDirectiveComponent, {
      className: 'UnexportedDirectiveComponent',
      filePath: 'unexported-directive.ts',
      lineNumber: 15,
    });
})();

```