# /out/host.directive.ts
```ts
import { Directive } from '@angular/core';
import { ATTRIBUTE_HOST, BINDING_HOST, STATIC_HOST } from './host';
// @ts-ignore
import * as i0 from '@angular/core';

export class StaticHostDirective {
  value = '';
  onClick() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<StaticHostDirective, never> =
    function StaticHostDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || StaticHostDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    StaticHostDirective,
    '[static-host]',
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
      type: StaticHostDirective,
      selectors: [['', 'static-host', '']],
      hostVars: 1,
      hostBindings: function StaticHostDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵlistener('click', function StaticHostDirective_click_HostBindingHandler(): any {
            return ctx.onClick();
          });
        }
        if (rf & 2) {
          i0.ɵɵattribute('static', ctx.value);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        StaticHostDirective,
        [{ type: Directive, args: [{ selector: '[static-host]', host: STATIC_HOST }] }],
        null,
        null,
      );
  }
}

export class BindingHostDirective {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<BindingHostDirective, never> =
    function BindingHostDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || BindingHostDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    BindingHostDirective,
    '[binding-host]',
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
      type: BindingHostDirective,
      selectors: [['', 'binding-host', '']],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        BindingHostDirective,
        [{ type: Directive, args: [{ selector: '[binding-host]', host: BINDING_HOST }] }],
        null,
        null,
      );
  }
}

export class AttributeHostDirective {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AttributeHostDirective, never> =
    function AttributeHostDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || AttributeHostDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    AttributeHostDirective,
    '[attribute-host]',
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
      type: AttributeHostDirective,
      selectors: [['', 'attribute-host', '']],
      hostAttrs: ['role', String('button')],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AttributeHostDirective,
        [{ type: Directive, args: [{ selector: '[attribute-host]', host: ATTRIBUTE_HOST }] }],
        null,
        null,
      );
  }
}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/host.directive.ts",
      "category": "error",
      "code": 5001,
      "messageText": "Property binding must be string",
      "span": {
        "start": 287,
        "end": 299
      }
    }
  ]
}

```