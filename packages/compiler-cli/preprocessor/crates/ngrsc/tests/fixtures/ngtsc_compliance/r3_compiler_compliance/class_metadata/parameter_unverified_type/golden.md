# /out/parameter_unverified_type.ts
```ts
import { Injectable, Optional } from '@angular/core';
import { SomeService } from './external';
// @ts-ignore
import * as i0 from '@angular/core';

export class LocalService {}

export class ParameterizedInjectable {
  constructor(local: LocalService, external: SomeService, optionalExternal: SomeService) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ParameterizedInjectable, [null, null, { optional: true }]> =
    function ParameterizedInjectable_Factory(__ngFactoryType__: any): any {
      /* @ts-ignore */
      return new (__ngFactoryType__ || ParameterizedInjectable)(
        i0.ɵɵinject(LocalService),
        i0.ɵɵinject(SomeService),
        i0.ɵɵinject(SomeService, 8),
      );
    };
  // @ts-ignore
  static ɵprov: i0.ɵɵInjectableDeclaration<any> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjectable({
      token: ParameterizedInjectable,
      factory: ParameterizedInjectable.ɵfac,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ParameterizedInjectable,
        [{ type: Injectable }],
        (): any => [
          { type: LocalService },
          {
            /* @ts-ignore */
            type: SomeService,
          },
          {
            /* @ts-ignore */
            type: SomeService,
            decorators: [{ type: Optional }],
          },
        ],
        null,
      );
  }
}

```