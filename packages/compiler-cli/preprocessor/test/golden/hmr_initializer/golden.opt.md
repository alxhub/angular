# /out/app.component.ngtypecheck.ts
```ts
/**
 * TCB for /app.component.ts
 * @generated
 */

import * as i0 from './app.component';
import * as i1 from './child.component';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.AppComponent) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*678,704*/ = null! as i1.ChildComponent; /*T:VAE*/
    _t1.label /*690,695*/ = this.name /*698,702*/ /*698,702*/ /*689,703*/;
  }
}

```

# /out/app.component.ts
```ts
import { Component, inject } from '@angular/core';
import { ChildComponent } from './child.component';
import { HighlightDirective } from './highlight.directive';
import { APP_NAME } from './tokens';
// @ts-ignore
import * as i0 from '@angular/core';

const enum Size {
  Small = 'small',
  Large = 'large',
}

const DEFAULT_LABEL = 'hello';

function labelFactory() {
  return DEFAULT_LABEL;
}

class Unrelated {}

// `HighlightDirective` is not used by the template, but HMR keeps every dependency in scope.
export class AppComponent {
  name = inject(APP_NAME);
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
      features: [
        i0.ɵɵProvidersFeature([
          { provide: APP_NAME, useFactory: labelFactory },
          { provide: 'size', useValue: Size.Large },
        ]),
      ],
      decls: 1,
      vars: 1,
      consts: [[3, 'label']],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'app-child', 0);
        }
        if (rf & 2) {
          i0.ɵɵproperty('label', ctx.name);
        }
      },
      dependencies: [ChildComponent, HighlightDirective],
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
                imports: [ChildComponent, HighlightDirective],
                providers: [
                  { provide: APP_NAME, useFactory: labelFactory },
                  { provide: 'size', useValue: Size.Large },
                ],
                template: '<app-child [label]="name"></app-child>',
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
      lineNumber: 29,
    });
})();
((): any => {
  const id = 'app.component.ts%40AppComponent';
  function AppComponent_HmrLoad(t: any): any {
    // @ts-ignore
    import(/* @vite-ignore */ i0.ɵɵgetReplaceMetadataURL(id, t, import.meta.url)).then(
      (m: any): any =>
        m.default &&
        i0.ɵɵreplaceMetadata(
          AppComponent,
          m.default,
          [i0],
          [
            APP_NAME,
            labelFactory,
            { Small: 'small', Large: 'large' },
            ChildComponent,
            HighlightDirective,
            Component,
          ],
          import.meta,
          id,
        ),
    );
  }
  (typeof ngDevMode === 'undefined' || ngDevMode) && AppComponent_HmrLoad(Date.now());
  // @ts-ignore
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    import.meta.hot &&
    import.meta.hot.on(
      'angular:component-update',
      (d: any): any => d.id === id && AppComponent_HmrLoad(d.timestamp),
    );
})();

new Unrelated();

```

# /out/child.component.ngtypecheck.ts
```ts
/**
 * TCB for /child.component.ts
 * @generated
 */

import * as i0 from './child.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ChildComponent) {
  if (true) {
    '' + this.label /*111,116*/ /*111,116*/;
  }
}

```

# /out/child.component.ts
```ts
import { Component, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class ChildComponent {
  label = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ChildComponent, never> = function ChildComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ChildComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ChildComponent,
    'app-child',
    never,
    { 'label': { 'alias': 'label'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: ChildComponent,
      selectors: [['app-child']],
      inputs: { label: 'label' },
      decls: 2,
      vars: 1,
      template: function ChildComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'span');
          i0.ɵɵtext(1);
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate(ctx.label);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ChildComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-child',
                template: '<span>{{ label }}</span>',
              },
            ],
          },
        ],
        null,
        { label: [{ type: Input }] },
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(ChildComponent, {
      className: 'ChildComponent',
      filePath: 'child.component.ts',
      lineNumber: 7,
    });
})();
((): any => {
  const id = 'child.component.ts%40ChildComponent';
  function ChildComponent_HmrLoad(t: any): any {
    // @ts-ignore
    import(/* @vite-ignore */ i0.ɵɵgetReplaceMetadataURL(id, t, import.meta.url)).then(
      (m: any): any =>
        m.default &&
        i0.ɵɵreplaceMetadata(ChildComponent, m.default, [i0], [Component, Input], import.meta, id),
    );
  }
  (typeof ngDevMode === 'undefined' || ngDevMode) && ChildComponent_HmrLoad(Date.now());
  // @ts-ignore
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    import.meta.hot &&
    import.meta.hot.on(
      'angular:component-update',
      (d: any): any => d.id === id && ChildComponent_HmrLoad(d.timestamp),
    );
})();

```

# /out/highlight.directive.ts
```ts
import { Directive } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class HighlightDirective {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<HighlightDirective, never> =
    function HighlightDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || HighlightDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    HighlightDirective,
    '[appHighlight]',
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
      type: HighlightDirective,
      selectors: [['', 'appHighlight', '']],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        HighlightDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[appHighlight]',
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