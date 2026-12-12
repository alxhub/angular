# /out/app/themed.component.ngtypecheck.ts
```ts
/**
 * TCB for /app/themed.component.ts
 * @generated
 */

import * as i0 from './themed.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.NoneComponent) {
  if (true) {
  }
}

/*tcb2*/
function _tcb2(this: i0.ShadowComponent) {
  if (true) {
  }
}

/*tcb3*/
function _tcb3(this: i0.EmulatedComponent) {
  if (true) {
  }
}

/*tcb4*/
function _tcb4(this: i0.CommentOnlyComponent) {
  if (true) {
  }
}

```

# /out/app/themed.component.ts
```ts
import { Component, ViewEncapsulation } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 =
  '\n  @property --%NS%size {\n    syntax: "<length>";\n    inherits: true;\n    initial-value: 4px;\n  }\n  .box {\n    --%NS%gap: 2px;\n    --brand: teal;\n    padding: var(--%NS%size) var(--%NS%gap, 1px);\n    color: var(--brand);\n    content: "--not-a-variable";\n  }\n  .box--modifier { margin: 0; }\n';

const THEME = `
  @property --size {
    syntax: "<length>";
    inherits: true;
    initial-value: 4px;
  }
  .box {
    --gap: 2px;
    --global--brand: teal;
    padding: var(--size) var(--gap, 1px);
    color: var(--global--brand);
    content: "--not-a-variable";
  }
  .box--modifier { margin: 0; }
`;

export class NoneComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NoneComponent, never> = function NoneComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NoneComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NoneComponent,
    'app-none',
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
      type: NoneComponent,
      selectors: [['app-none']],
      decls: 2,
      vars: 0,
      consts: [[1, 'box']],
      template: function NoneComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div', 0);
          i0.ɵɵtext(1, 'None');
          i0.ɵɵdomElementEnd();
        }
      },
      styles: [_c0],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NoneComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-none',
                template: '<div class="box">None</div>',
                encapsulation: ViewEncapsulation.None,
                styles: [
                  '\n  @property --size {\n    syntax: "<length>";\n    inherits: true;\n    initial-value: 4px;\n  }\n  .box {\n    --gap: 2px;\n    --global--brand: teal;\n    padding: var(--size) var(--gap, 1px);\n    color: var(--global--brand);\n    content: "--not-a-variable";\n  }\n  .box--modifier { margin: 0; }\n',
                ],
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
    i0.ɵsetClassDebugInfo(NoneComponent, {
      className: 'NoneComponent',
      filePath: 'app/themed.component.ts',
      lineNumber: 25,
    });
})();

export class ShadowComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ShadowComponent, never> = function ShadowComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ShadowComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ShadowComponent,
    'app-shadow',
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
      type: ShadowComponent,
      selectors: [['app-shadow']],
      decls: 2,
      vars: 0,
      consts: [[1, 'box']],
      template: function ShadowComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div', 0);
          i0.ɵɵtext(1, 'Shadow');
          i0.ɵɵdomElementEnd();
        }
      },
      styles: [_c0],
      encapsulation: 3,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ShadowComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-shadow',
                template: '<div class="box">Shadow</div>',
                encapsulation: ViewEncapsulation.ShadowDom,
                styles: [
                  '\n  @property --size {\n    syntax: "<length>";\n    inherits: true;\n    initial-value: 4px;\n  }\n  .box {\n    --gap: 2px;\n    --global--brand: teal;\n    padding: var(--size) var(--gap, 1px);\n    color: var(--global--brand);\n    content: "--not-a-variable";\n  }\n  .box--modifier { margin: 0; }\n',
                ],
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
    i0.ɵsetClassDebugInfo(ShadowComponent, {
      className: 'ShadowComponent',
      filePath: 'app/themed.component.ts',
      lineNumber: 33,
    });
})();

export class EmulatedComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<EmulatedComponent, never> =
    function EmulatedComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || EmulatedComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    EmulatedComponent,
    'app-emulated',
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
      type: EmulatedComponent,
      selectors: [['app-emulated']],
      decls: 2,
      vars: 0,
      consts: [[1, 'box']],
      template: function EmulatedComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div', 0);
          i0.ɵɵtext(1, 'Emulated');
          i0.ɵɵdomElementEnd();
        }
      },
      styles: [
        '@property --%NS%size {\n    syntax: "<length>";\n    inherits: true;\n    initial-value: 4px;\n  }\n  .box[_ngcontent-%COMP%] {\n    --%NS%gap: 2px;\n    --brand: teal;\n    padding: var(--%NS%size) var(--%NS%gap, 1px);\n    color: var(--brand);\n    content: "--not-a-variable";\n  }\n  .box--modifier[_ngcontent-%COMP%] { margin: 0; }',
      ],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        EmulatedComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-emulated',
                template: '<div class="box">Emulated</div>',
                styles: [
                  '\n  @property --size {\n    syntax: "<length>";\n    inherits: true;\n    initial-value: 4px;\n  }\n  .box {\n    --gap: 2px;\n    --global--brand: teal;\n    padding: var(--size) var(--gap, 1px);\n    color: var(--global--brand);\n    content: "--not-a-variable";\n  }\n  .box--modifier { margin: 0; }\n',
                ],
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
    i0.ɵsetClassDebugInfo(EmulatedComponent, {
      className: 'EmulatedComponent',
      filePath: 'app/themed.component.ts',
      lineNumber: 40,
    });
})();

export class CommentOnlyComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<CommentOnlyComponent, never> =
    function CommentOnlyComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || CommentOnlyComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    CommentOnlyComponent,
    'app-comment-only',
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
      type: CommentOnlyComponent,
      selectors: [['app-comment-only']],
      decls: 2,
      vars: 0,
      template: function CommentOnlyComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div');
          i0.ɵɵtext(1, 'Only a comment');
          i0.ɵɵdomElementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        CommentOnlyComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-comment-only',
                template: '<div>Only a comment</div>',
                styles: ['/* nothing left once the comment is dropped */'],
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
    i0.ɵsetClassDebugInfo(CommentOnlyComponent, {
      className: 'CommentOnlyComponent',
      filePath: 'app/themed.component.ts',
      lineNumber: 47,
    });
})();

```