# /out/app.component.ngtypecheck.ts
```ts
/**
 * TCB for /app.component.ts
 * @generated
 */

import * as i0 from './app.component';
import * as i1 from './child.directive';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.AppComponent) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*146,199*/ = null! as i1.ChildDirective; /*T:VAE*/
    _t1.value /*158,163*/ = 1 /*166,167*/ /*157,168*/;
    _t1['changed'] /*170,177*/
      .subscribe(($event /*T:EP*/): any => {
        this.onChanged(/*180,189*/ $event /*190,196*/) /*180,197*/;
      }) /*169,198*/;
  }
}

```

# /out/app.component.ts
```ts
import { Component } from '@angular/core';
import { ChildDirective } from './child.directive';
// @ts-ignore
import * as i0 from '@angular/core';

export class AppComponent {
  onChanged(value: number) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never> = function AppComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AppComponent,
    'app-root',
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
      type: AppComponent,
      selectors: [['app-root']],
      decls: 1,
      vars: 1,
      consts: [['child', '', 3, 'changed', 'value']],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'div', 0);
          i0.ɵɵlistener(
            'changed',
            function AppComponent_Template_div_changed_0_listener($event: any): any {
              return ctx.onChanged($event);
            },
          );
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵproperty('value', 1);
        }
      },
      dependencies: [ChildDirective],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AppComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-root',
                template: `<div child [value]="1" (changed)="onChanged($event)"></div>`,
                imports: [ChildDirective],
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
    i0.ɵsetClassDebugInfo(AppComponent, {
      className: 'AppComponent',
      filePath: 'app.component.ts',
      lineNumber: 9,
    });
})();

```

# /out/base.directive.ts
```ts
import { Directive, EventEmitter } from '@angular/core';
import { CHANGED_OUTPUT, VALUE_INPUT } from './names';
// @ts-ignore
import * as i0 from '@angular/core';

export class BaseDirective {
  value = 0;
  changed = new EventEmitter<number>();
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<BaseDirective, never> = function BaseDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || BaseDirective)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    BaseDirective,
    '[base]',
    never,
    { 'value': { 'alias': 'value'; 'required': false } },
    { 'changed': 'changed' },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: BaseDirective,
      selectors: [['', 'base', '']],
      inputs: { value: 'value' },
      outputs: { changed: 'changed' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        BaseDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[base]',
                inputs: [VALUE_INPUT],
                outputs: [CHANGED_OUTPUT],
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

# /out/child.directive.ts
```ts
import { Directive } from '@angular/core';
import { BaseDirective } from './base.directive';
// @ts-ignore
import * as i0 from '@angular/core';

export class ChildDirective extends BaseDirective {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ChildDirective, never> =
    // @ts-ignore
    /*@__PURE__*/ ((): any => {
      let ɵChildDirective_BaseFactory: any;
      return function ChildDirective_Factory(__ngFactoryType__: any): any {
        return (
          ɵChildDirective_BaseFactory ||
          (ɵChildDirective_BaseFactory = i0.ɵɵgetInheritedFactory(ChildDirective))
        )(__ngFactoryType__ || ChildDirective);
      };
    })();
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    ChildDirective,
    '[child]',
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
      type: ChildDirective,
      selectors: [['', 'child', '']],
      features: [i0.ɵɵInheritDefinitionFeature],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ChildDirective,
        [{ type: Directive, args: [{ selector: '[child]' }] }],
        null,
        null,
      );
  }
}

```