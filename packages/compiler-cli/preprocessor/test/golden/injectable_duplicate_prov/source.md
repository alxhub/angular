# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["services.ts"]
}
```

# /services.ts

```ts
import {Injectable, ɵɵdefineInjectable} from '@angular/core';

// NG9001: the compiler generates `ɵprov`, so the class cannot declare one; it is not compiled.
@Injectable({providedIn: 'root'})
export class WithProv {
  static ɵprov = ɵɵdefineInjectable({token: WithProv, factory: () => new WithProv()});
}

// No error: an injectable without `ɵprov`.
@Injectable({providedIn: 'root'})
export class WithoutProv {}
```
