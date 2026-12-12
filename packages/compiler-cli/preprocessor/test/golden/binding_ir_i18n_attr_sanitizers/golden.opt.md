# /out/i18n_attrs.ngtypecheck.ts
```ts
/**
 * TCB for /i18n_attrs.ts
 * @generated
 */

import * as i0 from './i18n_attrs';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.I18nAttrSanitizersCmp) {
  if (true) {
    '' + this.url /*637,640*/ /*637,640*/;
    '' + this.name /*671,675*/ /*671,675*/;
    this.name; /*719,723*/ /*719,723*/
  }
}

```

# /out/i18n_attrs.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// A translated static attribute is const-collected with the variable holding its message,
// wrapped in the sanitizer (or validator) of its security context. Translated bindings become
// `ɵɵi18nAttributes` expressions, which are not sanitized at compile time.
export class I18nAttrSanitizersCmp {
  url = 'https://angular.dev';
  name = 'Angular';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<I18nAttrSanitizersCmp, never> =
    function I18nAttrSanitizersCmp_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || I18nAttrSanitizersCmp)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    I18nAttrSanitizersCmp,
    'i18n-attr-sanitizers-cmp',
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
      type: I18nAttrSanitizersCmp,
      selectors: [['i18n-attr-sanitizers-cmp']],
      decls: 10,
      vars: 3,
      consts: (): any => {
        let i18n_0;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_7020643132235754321$$I18N_ATTRS_TS_0 =
            /* @ts-ignore */
            goog.getMsg('https://angular.dev');
          i18n_0 = MSG_EXTERNAL_7020643132235754321$$I18N_ATTRS_TS_0;
        } else {
          /* @ts-ignore */
          i18n_0 = $localize`https://angular.dev`;
        }
        let i18n_1;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_4447668871712407032$$I18N_ATTRS_TS_1 =
            /* @ts-ignore */
            goog.getMsg('Docs');
          i18n_1 = MSG_EXTERNAL_4447668871712407032$$I18N_ATTRS_TS_1;
        } else {
          /* @ts-ignore */
          i18n_1 = $localize`Docs`;
        }
        let i18n_2;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_7023834782997869305$$I18N_ATTRS_TS_2 =
            /* @ts-ignore */
            goog.getMsg('/submit');
          i18n_2 = MSG_EXTERNAL_7023834782997869305$$I18N_ATTRS_TS_2;
        } else {
          /* @ts-ignore */
          i18n_2 = $localize`/submit`;
        }
        let i18n_3;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_5965525947125424482$$I18N_ATTRS_TS_3 =
            /* @ts-ignore */
            goog.getMsg('color: red');
          i18n_3 = MSG_EXTERNAL_5965525947125424482$$I18N_ATTRS_TS_3;
        } else {
          /* @ts-ignore */
          i18n_3 = $localize`color: red`;
        }
        let i18n_4;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_5011416569320129828$$I18N_ATTRS_TS_4 =
            /* @ts-ignore */
            goog.getMsg('opacity');
          i18n_4 = MSG_EXTERNAL_5011416569320129828$$I18N_ATTRS_TS_4;
        } else {
          /* @ts-ignore */
          i18n_4 = $localize`opacity`;
        }
        let i18n_5;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_4550958265168690830$$I18N_ATTRS_TS_5 =
            /* @ts-ignore */
            goog.getMsg('Logo');
          i18n_5 = MSG_EXTERNAL_4550958265168690830$$I18N_ATTRS_TS_5;
        } else {
          /* @ts-ignore */
          i18n_5 = $localize`Logo`;
        }
        let i18n_6;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_5668579457443786537$$I18N_ATTRS_TS_6 =
            /* @ts-ignore */
            goog.getMsg(
              '{$interpolation}',
              { 'interpolation': '\uFFFD0\uFFFD' },
              { original_code: { 'interpolation': '{{ url }}' } },
            );
          i18n_6 = MSG_EXTERNAL_5668579457443786537$$I18N_ATTRS_TS_6;
        } else {
          /* @ts-ignore */
          i18n_6 = $localize`${'\uFFFD0\uFFFD'}:INTERPOLATION:`;
        }
        let i18n_7;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_3771704108176831903$$I18N_ATTRS_TS_7 =
            /* @ts-ignore */
            goog.getMsg(
              'Hello {$interpolation}',
              { 'interpolation': '\uFFFD0\uFFFD' },
              { original_code: { 'interpolation': '{{ name }}' } },
            );
          i18n_7 = MSG_EXTERNAL_3771704108176831903$$I18N_ATTRS_TS_7;
        } else {
          /* @ts-ignore */
          i18n_7 = $localize`Hello ${'\uFFFD0\uFFFD'}:INTERPOLATION:`;
        }
        return [
          ['href', i18n_6, 'title', i18n_7],
          ['href', i0.ɵɵsanitizeUrl(i18n_0), 'title', i18n_1],
          ['action', i0.ɵɵsanitizeUrl(i18n_2)],
          [2, 'color', 'red'],
          ['attributeName', i0.ɵɵvalidateAttribute(i18n_4, ':svg:animate', 'attributeName')],
          [6, 'href', 'title'],
          ['alt', i18n_5, 3, 'title'],
        ];
      },
      template: function I18nAttrSanitizersCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'a', 1);
          i0.ɵɵtext(1, 'docs');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElement(2, 'form', 2)(3, 'div', 3);
          i0.ɵɵnamespaceSVG();
          i0.ɵɵdomElementStart(4, 'svg');
          i0.ɵɵdomElement(5, 'animate', 4);
          i0.ɵɵdomElementEnd();
          i0.ɵɵnamespaceHTML();
          i0.ɵɵdomElementStart(6, 'a', 5);
          i0.ɵɵi18nAttributes(7, 0);
          i0.ɵɵtext(8, 'bound');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElement(9, 'img', 6);
        }
        if (rf & 2) {
          i0.ɵɵadvance(6);
          i0.ɵɵi18nExp(ctx.url)(ctx.name);
          i0.ɵɵi18nApply(7);
          i0.ɵɵadvance(3);
          i0.ɵɵdomProperty('title', ctx.name);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        I18nAttrSanitizersCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'i18n-attr-sanitizers-cmp',
                template: `
    <a href="https://angular.dev" i18n-href title="Docs" i18n-title>docs</a>
    <form action="/submit" i18n-action></form>
    <div style="color: red" i18n-style></div>
    <svg><animate attributeName="opacity" i18n-attributeName></animate></svg>
    <a href="{{ url }}" i18n-href title="Hello {{ name }}" i18n-title>bound</a>
    <img [title]="name" i18n-title alt="Logo" i18n-alt />
  `,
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
    i0.ɵsetClassDebugInfo(I18nAttrSanitizersCmp, {
      className: 'I18nAttrSanitizersCmp',
      filePath: 'i18n_attrs.ts',
      lineNumber: 17,
    });
})();

```