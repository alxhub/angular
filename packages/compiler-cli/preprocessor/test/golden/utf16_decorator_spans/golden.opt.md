# /out/utf16-decorator-spans.ngtypecheck.ts
```ts
/**
 * TCB for /utf16-decorator-spans.ts
 * @generated
 */

import * as i0 from './utf16-decorator-spans';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.AppComponent) {
  if (true) {
  }
}

```

# /out/utf16-decorator-spans.ts
```ts
// Ünïcödé before the imports shifts every UTF-16 offset behind it: é 😊 ✓
import {
  Component,
  Directive,
  Inject,
  Injectable,
  InjectionToken,
  Input,
  Optional,
} from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export const LABEL = new InjectionToken<string>('läbel 😊');

/** Ünïcödé in a JSDoc comment: 日本語 */
export class LabelService {
  constructor(readonly label: string | null) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LabelService, [{ optional: true }]> =
    function LabelService_Factory(__ngFactoryType__: any): any {
      /* @ts-ignore */
      return new (__ngFactoryType__ || LabelService)(i0.ɵɵinject(LABEL, 8));
    };
  // @ts-ignore
  static ɵprov: i0.ɵɵInjectableDeclaration<any> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjectable({
      token: LabelService,
      factory: LabelService.ɵfac,
      providedIn: 'root',
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LabelService,
        [{ type: Injectable, args: [{ providedIn: 'root' }] }],
        (): any => [
          { type: undefined, decorators: [{ type: Optional }, { type: Inject, args: [LABEL] }] },
        ],
        null,
      );
  }
}

export class TooltipDirective {
  text = '';

  constructor(
    readonly label: string,
    readonly service: LabelService,
  ) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TooltipDirective, never> = function TooltipDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    /* @ts-ignore */
    return new (__ngFactoryType__ || TooltipDirective)(
      i0.ɵɵdirectiveInject(LABEL),
      i0.ɵɵdirectiveInject(LabelService),
    );
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    TooltipDirective,
    '[appTooltip]',
    never,
    { 'text': { 'alias': 't\u00F6\u00F6ltip\uD83D\uDE0A'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: TooltipDirective,
      selectors: [['', 'appTooltip', '']],
      inputs: { text: [0, 't\u00F6\u00F6ltip\uD83D\uDE0A', 'text'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TooltipDirective,
        [{ type: Directive, args: [{ selector: '[appTooltip]', standalone: true }] }],
        (): any => [
          { type: undefined, decorators: [{ type: Inject, args: [LABEL] }] },
          { type: LabelService },
        ],
        { text: [{ type: Input, args: ['tööltip😊'] }] },
      );
  }
}

export class AppComponent {
  title = 'çà';

  constructor(readonly label: string) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never> = function AppComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    /* @ts-ignore */
    return new (__ngFactoryType__ || AppComponent)(i0.ɵɵdirectiveInject(LABEL));
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AppComponent,
    'app-root',
    never,
    { 'title': { 'alias': 't\u00EEtle\uD83D\uDE0A'; 'required': false } },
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
      inputs: { title: [0, 't\u00EEtle\uD83D\uDE0A', 'title'] },
      decls: 2,
      vars: 0,
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'p');
          i0.ɵɵtext(1, 'Gr\u00FC\u00DFe \uD83D\uDE0A');
          i0.ɵɵdomElementEnd();
        }
      },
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
                template: `<p>Grüße 😊</p>`,
                standalone: true,
              },
            ],
          },
        ],
        (): any => [{ type: undefined, decorators: [{ type: Inject, args: [LABEL] }] }],
        { title: [{ type: Input, args: [{ alias: 'tîtle😊' }] }] },
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(AppComponent, {
      className: 'AppComponent',
      filePath: 'utf16-decorator-spans.ts',
      lineNumber: 24,
    });
})();

```