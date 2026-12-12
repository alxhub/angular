# /out/services.ts
```ts
import { Injectable, ɵɵdefineInjectable } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// NG9001: the compiler generates `ɵprov`, so the class cannot declare one; it is not compiled.
@Injectable({ providedIn: 'root' })
export class WithProv {
  static ɵprov = ɵɵdefineInjectable({ token: WithProv, factory: () => new WithProv() });
}

// No error: an injectable without `ɵprov`.
export class WithoutProv {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<WithoutProv, never> = function WithoutProv_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || WithoutProv)();
  };
  // @ts-ignore
  static ɵprov: i0.ɵɵInjectableDeclaration<any> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjectable({
      token: WithoutProv,
      factory: WithoutProv.ɵfac,
      providedIn: 'root',
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        WithoutProv,
        [{ type: Injectable, args: [{ providedIn: 'root' }] }],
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
      "filePath": "/services.ts",
      "category": "error",
      "code": 9001,
      "messageText": "Injectables cannot contain a static ɵprov property, because the compiler is going to generate one.",
      "span": {
        "start": 226,
        "end": 231
      }
    }
  ]
}

```