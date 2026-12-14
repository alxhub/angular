# /out/dirs.ts
```ts
import { Directive, HostBinding } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class Dir1 {
  onClick = 'alert(1)';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Dir1, never> = function Dir1_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Dir1)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Dir1,
    '[test1]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: Dir1, selectors: [['', 'test1', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(Dir1, [{ type: Directive, args: [{ selector: '[test1]' }] }], null, {
        onClick: [{ type: HostBinding, args: ['attr.onclick'] }],
      });
  }
}

export class Dir2 {
  onClickProp = 'alert(1)';
  title = 'kept';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Dir2, never> = function Dir2_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Dir2)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Dir2,
    '[test2]',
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
      type: Dir2,
      selectors: [['', 'test2', '']],
      hostVars: 1,
      hostBindings: function Dir2_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵattribute('title', ctx.title);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(Dir2, [{ type: Directive, args: [{ selector: '[test2]' }] }], null, {
        onClickProp: [{ type: HostBinding, args: ['onclick'] }],
        title: [{ type: HostBinding, args: ['attr.title'] }],
      });
  }
}

export class Dir3 {
  isOnline = true;
  colorOnly = 'red';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Dir3, never> = function Dir3_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Dir3)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Dir3,
    '[test3]',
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
      type: Dir3,
      selectors: [['', 'test3', '']],
      hostVars: 4,
      hostBindings: function Dir3_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵstyleProp('color:only', ctx.colorOnly);
          i0.ɵɵclassProp('hover:online', ctx.isOnline);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(Dir3, [{ type: Directive, args: [{ selector: '[test3]' }] }], null, {
        isOnline: [{ type: HostBinding, args: ['class.hover:online'] }],
        colorOnly: [{ type: HostBinding, args: ['style.color:only'] }],
      });
  }
}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/dirs.ts",
      "category": "error",
      "code": 5001,
      "messageText": "Binding to event attribute 'onclick' is disallowed for security reasons, please use (click)=...",
      "span": {
        "start": 115,
        "end": 143
      }
    },
    {
      "filePath": "/dirs.ts",
      "category": "error",
      "code": 5001,
      "messageText": "Binding to event property 'onclick' is disallowed for security reasons, please use (click)=...\nIf 'onclick' is a directive input, make sure the directive is imported by the current module.",
      "span": {
        "start": 227,
        "end": 250
      }
    }
  ]
}

```