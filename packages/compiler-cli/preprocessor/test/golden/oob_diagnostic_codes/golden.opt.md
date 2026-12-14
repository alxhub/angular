# /out/oob_diagnostic_codes.ngtypecheck.ts
```ts
/**
 * TCB for /oob_diagnostic_codes.ts
 * @generated
 */

import * as i0 from './oob_diagnostic_codes';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.FooA) {
  if (true) {
  }
}

/*tcb2*/
function _tcb2(this: i0.FooB) {
  if (true) {
  }
}

/*tcb3*/
function _tcb3(this: i0.MyApp) {
  if (true) {
    var _t1 = null! as
      | { (): string; set: (v: string) => void }
      | { (): number | null; set: (v: number | null) => void }; /*T:VAE*/
    _t1 = this
      .field /*941,946*/ /*941,946*/
      () /*D:ignore*/.value; /*941,946*/
    var _t2 /*T:DIR:0*/ /*921,990*/ = null! as i0.FormField; /*T:VAE*/
    _t2.formField /*929,938*/ = this.field /*941,946*/ /*941,946*/; /*928,947*/
    this.text; /*957,961*/ /*957,961*/
    this.limit; /*975,980*/ /*975,980*/
    var _t3 = null! as
      | { (): string; set: (v: string) => void }
      | { (): number | null; set: (v: number | null) => void }; /*T:VAE*/
    _t3 = this
      .field /*1015,1020*/ /*1015,1020*/
      () /*D:ignore*/.value; /*1015,1020*/
    var _t4 /*T:DIR:0*/ /*995,1039*/ = null! as i0.FormField; /*T:VAE*/
    _t4.formField /*1003,1012*/ = this.field /*1015,1020*/ /*1015,1020*/; /*1002,1021*/
    this.text; /*1033,1037*/ /*1033,1037*/
    var _t5 /*995,1039*/ = document.createElement('input'); /*995,1039*/ /*995,1039*/
    _t5.addEventListener(/*1024,1029*/ 'valueChange', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t5>($event.target);
      this.text; /*1033,1037*/ /*1033,1037*/
    }); /*1022,1038*/
  }
}

/* Diagnostics:
 - (799, 804) Multiple components match node with tagname foo: 'FooA', 'FooB'.
 - (823, 831) Trigger with no target can only be placed on an @defer that has a @placeholder block with exactly one root element node
 - (1045, 1048) Input declared in DuplicateHostDir.inp is exposed under the following conflicting names: "foo", "alias". An input can only be exposed under a single name.
 - (948, 962) Binding to '[value]' is not allowed on nodes using the '[formField]' directive
 - (963, 981) Binding to '[attr.max]' is not allowed on nodes using the '[formField]' directive
 - (982, 989) Setting the 'min' attribute is not allowed on nodes using the '[formField]' directive
 - (1022, 1038) Binding to '[(value)]' is not allowed on nodes using the '[formField]' directive
*/

```

# /out/oob_diagnostic_codes.ts
```ts
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function MyApp_Defer_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'span');
    i0.ɵɵtext(1, 'Loaded');
    i0.ɵɵelementEnd();
  }
}
function MyApp_DeferPlaceholder_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelement(0, 'div')(1, 'div');
  }
}

const ɵNgFieldDirective = Symbol();

export class FormField {
  formField: any;
  [ɵNgFieldDirective] = true;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<FormField, never> = function FormField_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || FormField)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    FormField,
    '[formField]',
    never,
    { 'formField': { 'alias': 'formField'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: FormField,
      selectors: [['', 'formField', '']],
      inputs: { formField: 'formField' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        FormField,
        [{ type: Directive, args: [{ selector: '[formField]' }] }],
        null,
        { formField: [{ type: Input }] },
      );
  }
}

export class FooA {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<FooA, never> = function FooA_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || FooA)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<FooA, 'foo', never, {}, {}, never, never, true, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: FooA,
      selectors: [['foo']],
      decls: 0,
      vars: 0,
      template: function FooA_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        FooA,
        [{ type: Component, args: [{ selector: 'foo', template: '' }] }],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(FooA, {
      className: 'FooA',
      filePath: 'oob_diagnostic_codes.ts',
      lineNumber: 12,
    });
})();

export class FooB {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<FooB, never> = function FooB_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || FooB)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<FooB, 'foo', never, {}, {}, never, never, true, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: FooB,
      selectors: [['foo']],
      decls: 0,
      vars: 0,
      template: function FooB_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        FooB,
        [{ type: Component, args: [{ selector: 'foo', template: '' }] }],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(FooB, {
      className: 'FooB',
      filePath: 'oob_diagnostic_codes.ts',
      lineNumber: 15,
    });
})();

export class DuplicateHostDir {
  inp: any;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DuplicateHostDir, never> = function DuplicateHostDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DuplicateHostDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DuplicateHostDir,
    never,
    never,
    { 'inp': { 'alias': 'foo'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: DuplicateHostDir,
      inputs: { inp: [0, 'foo', 'inp'] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(DuplicateHostDir, [{ type: Directive }], null, {
        inp: [{ type: Input, args: [{ alias: 'foo' }] }],
      });
  }
}

export class HostDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<HostDir, never> = function HostDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || HostDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    HostDir,
    never,
    never,
    {},
    {},
    never,
    never,
    true,
    [{ directive: typeof DuplicateHostDir; inputs: { 'foo': 'foo' }; outputs: {} }]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: HostDir,
      features: [
        i0.ɵɵHostDirectivesFeature([{ directive: DuplicateHostDir, inputs: ['foo', 'foo'] }]),
      ],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        HostDir,
        [
          {
            type: Directive,
            args: [{ hostDirectives: [{ directive: DuplicateHostDir, inputs: ['foo'] }] }],
          },
        ],
        null,
        null,
      );
  }
}

export class ConflictDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ConflictDir, never> = function ConflictDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ConflictDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    ConflictDir,
    '[conflictDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    [
      { directive: typeof HostDir; inputs: {}; outputs: {} },
      { directive: typeof DuplicateHostDir; inputs: { 'foo': 'alias' }; outputs: {} },
    ]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: ConflictDir,
      selectors: [['', 'conflictDir', '']],
      features: [
        i0.ɵɵHostDirectivesFeature([
          HostDir,
          { directive: DuplicateHostDir, inputs: ['foo', 'alias'] },
        ]),
      ],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ConflictDir,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[conflictDir]',
                hostDirectives: [HostDir, { directive: DuplicateHostDir, inputs: ['foo: alias'] }],
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

export class MyApp {
  field: any;
  text = '';
  limit = 10;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyApp, never> = function MyApp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyApp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MyApp,
    'my-app',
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
      type: MyApp,
      selectors: [['my-app']],
      decls: 8,
      vars: 5,
      consts: [
        ['min', '1', 3, 'formField', 'value'],
        [3, 'valueChange', 'formField', 'value'],
        ['conflictDir', ''],
      ],
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'foo');
          i0.ɵɵdomTemplate(1, MyApp_Defer_1_Template, 2, 0)(
            2,
            MyApp_DeferPlaceholder_2_Template,
            2,
            0,
          );
          i0.ɵɵdefer(3, 1, null, null, 2);
          i0.ɵɵdeferOnHover(0, -1);
          i0.ɵɵelementStart(5, 'input', 0);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(6, 'input', 1);
          i0.ɵɵcontrolCreate();
          i0.ɵɵtwoWayListener(
            'valueChange',
            function MyApp_Template_input_valueChange_6_listener($event: any): any {
              i0.ɵɵtwoWayBindingSet(ctx.text, $event) || (ctx.text = $event);
              return $event;
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵelement(7, 'div', 2);
        }
        if (rf & 2) {
          i0.ɵɵadvance(5);
          i0.ɵɵproperty('formField', ctx.field)('value', ctx.text);
          i0.ɵɵattribute('max', ctx.limit);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('formField', ctx.field);
          i0.ɵɵtwoWayProperty('value', ctx.text);
          i0.ɵɵcontrol();
        }
      },
      dependencies: [FormField, FooA, FooB, ConflictDir],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyApp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'my-app',
                imports: [FormField, FooA, FooB, ConflictDir],
                template: `
    <foo></foo>
    @defer (on hover) {
      <span>Loaded</span>
    } @placeholder {
      <div></div><div></div>
    }
    <input [formField]="field" [value]="text" [attr.max]="limit" min="1">
    <input [formField]="field" [(value)]="text">
    <div conflictDir></div>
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
    i0.ɵsetClassDebugInfo(MyApp, {
      className: 'MyApp',
      filePath: 'oob_diagnostic_codes.ts',
      lineNumber: 46,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8023,
      "messageText": "Multiple components match node with tagname foo: 'FooA', 'FooB'. Find more at https://next.angular.dev/errors/NG8023",
      "span": {
        "start": 799,
        "end": 804
      }
    },
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8020,
      "messageText": "Trigger with no target can only be placed on an @defer that has a @placeholder block with exactly one root element node",
      "span": {
        "start": 823,
        "end": 831
      }
    },
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8022,
      "messageText": "Binding to '[value]' is not allowed on nodes using the '[formField]' directive. Find more at https://next.angular.dev/errors/NG8022",
      "span": {
        "start": 948,
        "end": 962
      }
    },
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8022,
      "messageText": "Binding to '[attr.max]' is not allowed on nodes using the '[formField]' directive. Find more at https://next.angular.dev/errors/NG8022",
      "span": {
        "start": 963,
        "end": 981
      }
    },
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8022,
      "messageText": "Setting the 'min' attribute is not allowed on nodes using the '[formField]' directive. Find more at https://next.angular.dev/errors/NG8022",
      "span": {
        "start": 982,
        "end": 989
      }
    },
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8022,
      "messageText": "Binding to '[(value)]' is not allowed on nodes using the '[formField]' directive. Find more at https://next.angular.dev/errors/NG8022",
      "span": {
        "start": 1022,
        "end": 1038
      }
    },
    {
      "filePath": "/oob_diagnostic_codes.ts",
      "category": "error",
      "code": 8024,
      "messageText": "Input declared in DuplicateHostDir.inp is exposed under the following conflicting names: \"foo\", \"alias\". An input can only be exposed under a single name. Find more at https://next.angular.dev/errors/NG8024",
      "span": {
        "start": 1045,
        "end": 1048
      }
    }
  ]
}

```