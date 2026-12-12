# /out/namespaces.ts
```ts
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function SvgTemplateCmp__svg_g_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceSVG();
    i0.ɵɵelementStart(0, 'g', 4);
    i0.ɵɵelement(1, 'line', 5);
    i0.ɵɵelementEnd();
  }
}
function SvgTemplateCmp__svg_ng_template_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceSVG();
    i0.ɵɵelementStart(0, 'text');
    i0.ɵɵtext(1, 'inline');
    i0.ɵɵelementEnd();
  }
}
function SvgTemplateCmp_Conditional_4_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceSVG();
    i0.ɵɵelement(0, 'circle', 2);
  }
}
function SvgTemplateCmp_Conditional_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceSVG();
    i0.ɵɵelement(0, 'svg', 3);
  }
}
function SvgTemplateCmp_Conditional_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceMathML();
    i0.ɵɵelement(0, 'math');
  }
}

export class AppIf {
  appIf: unknown;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppIf, never> = function AppIf_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppIf)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    AppIf,
    '[appIf]',
    never,
    { 'appIf': { 'alias': 'appIf'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: AppIf,
      selectors: [['', 'appIf', '']],
      inputs: { appIf: 'appIf' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(AppIf, [{ type: Directive, args: [{ selector: '[appIf]' }] }], null, {
        appIf: [{ type: Input }],
      });
  }
}

// Elements take the namespace the HTML parser resolved into their name (`:svg:rect`), and
// `ɵɵnamespaceSVG` / `ɵɵnamespaceMathML` / `ɵɵnamespaceHTML` are emitted whenever the next
// element's namespace changes. `foreignObject` children are back in HTML.
export class SvgCmp {
  title = 'title';
  height = 4;
  href = '#shape';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SvgCmp, never> = function SvgCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || SvgCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    SvgCmp,
    'svg-cmp',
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
      type: SvgCmp,
      selectors: [['svg-cmp']],
      decls: 14,
      vars: 4,
      consts: [
        ['viewBox', '0 0 10 10', 0, 'xmlns', 'xlink', 'http://www.w3.org/1999/xlink'],
        [0, 'xlink', 'href', 'https://angular.dev'],
        ['width', '10', 1, 'box', 2, 'fill', 'red'],
        ['title', 'html again'],
        ['r', '1'],
        ['mathvariant', 'bold'],
      ],
      template: function SvgCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵnamespaceSVG();
          i0.ɵɵelementStart(0, 'svg', 0)(1, 'a', 1);
          i0.ɵɵelement(2, 'rect', 2);
          i0.ɵɵelementEnd();
          i0.ɵɵelement(3, 'use');
          i0.ɵɵelementStart(4, 'foreignObject');
          i0.ɵɵnamespaceHTML();
          i0.ɵɵelementStart(5, 'div', 3)(6, 'span');
          i0.ɵɵtext(7);
          i0.ɵɵelementEnd()()();
          i0.ɵɵnamespaceSVG();
          i0.ɵɵelement(8, 'circle', 4);
          i0.ɵɵelementEnd();
          i0.ɵɵnamespaceMathML();
          i0.ɵɵelementStart(9, 'math')(10, 'mi', 5);
          i0.ɵɵtext(11, 'x');
          i0.ɵɵelementEnd()();
          i0.ɵɵnamespaceHTML();
          i0.ɵɵelementStart(12, 'p');
          i0.ɵɵtext(13, 'html');
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵattribute('title', ctx.title, null, 'xlink');
          i0.ɵɵadvance();
          i0.ɵɵattribute('height', ctx.height);
          i0.ɵɵadvance();
          i0.ɵɵattribute('href', ctx.href, null, 'xlink');
          i0.ɵɵadvance(4);
          i0.ɵɵtextInterpolate(ctx.title);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SvgCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'svg-cmp',
                template: `
    <svg viewBox="0 0 10 10" xmlns:xlink="http://www.w3.org/1999/xlink">
      <a xlink:href="https://angular.dev" [attr.xlink:title]="title">
        <rect width="10" [attr.height]="height" class="box" style="fill: red"></rect>
      </a>
      <use [attr.xlink:href]="href"></use>
      <foreignObject>
        <div title="html again"><span>{{ title }}</span></div>
      </foreignObject>
      <circle r="1"></circle>
    </svg>
    <math><mi mathvariant="bold">x</mi></math>
    <p>html</p>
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
    i0.ɵsetClassDebugInfo(SvgCmp, {
      className: 'SvgCmp',
      filePath: 'namespaces.ts',
      lineNumber: 28,
    });
})();

// A structural template on an SVG element keeps the namespace: its function is named after the
// prefixed tag, and its view starts by switching to SVG.
export class SvgTemplateCmp {
  show = true;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SvgTemplateCmp, never> = function SvgTemplateCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || SvgTemplateCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    SvgTemplateCmp,
    'svg-template-cmp',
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
      type: SvgTemplateCmp,
      selectors: [['svg-template-cmp']],
      decls: 7,
      vars: 3,
      consts: [
        ['tpl', ''],
        ['class', 'group', 4, 'appIf'],
        ['r', '2'],
        ['data-root', 'yes'],
        [1, 'group'],
        ['x1', '0'],
      ],
      template: function SvgTemplateCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵnamespaceSVG();
          i0.ɵɵelementStart(0, 'svg');
          i0.ɵɵtemplate(1, SvgTemplateCmp__svg_g_1_Template, 2, 0, 'g', 1)(
            2,
            SvgTemplateCmp__svg_ng_template_2_Template,
            2,
            0,
            'ng-template',
            null,
            0,
            i0.ɵɵtemplateRefExtractor,
          );
          i0.ɵɵconditionalCreate(4, SvgTemplateCmp_Conditional_4_Template, 1, 0, 'circle', 2);
          i0.ɵɵelementEnd();
          i0.ɵɵconditionalCreate(
            5,
            SvgTemplateCmp_Conditional_5_Template,
            1,
            0,
            'svg',
            3,
          )(6, SvgTemplateCmp_Conditional_6_Template, 1, 0, 'math');
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵproperty('appIf', ctx.show);
          i0.ɵɵadvance(3);
          i0.ɵɵconditional(ctx.show ? 4 : -1);
          i0.ɵɵadvance();
          i0.ɵɵconditional(ctx.show ? 5 : 6);
        }
      },
      dependencies: i0.ɵɵgetComponentDepsFactory(SvgTemplateCmp, [AppIf]),
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SvgTemplateCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'svg-template-cmp',
                imports: [AppIf],
                template: `
    <svg>
      <g *appIf="show" class="group"><line x1="0"></line></g>
      <ng-template #tpl><text>inline</text></ng-template>
      @if (show) {
        <circle r="2"></circle>
      }
    </svg>
    @if (show) {
      <svg:svg data-root="yes"></svg:svg>
    } @else {
      <math></math>
    }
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
    i0.ɵsetClassDebugInfo(SvgTemplateCmp, {
      className: 'SvgTemplateCmp',
      filePath: 'namespaces.ts',
      lineNumber: 54,
    });
})();

```