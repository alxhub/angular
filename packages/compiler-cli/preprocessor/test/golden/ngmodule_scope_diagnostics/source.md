# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["app.module.ts"]
}
```

# /parts.ts

```ts
import {Component, Directive, Injectable} from '@angular/core';

@Component({selector: 'standalone-cmp', template: ''})
export class StandaloneCmp {}

@Directive({selector: '[legacy]', standalone: false})
export class LegacyDir {}

@Injectable()
export class NotAModule {}

export class PlainClass {}
```

# /app.module.ts

```ts
import {NgModule} from '@angular/core';
import {LegacyDir, NotAModule, PlainClass, StandaloneCmp} from './parts';

@NgModule({
  // NG6001: a plain class is not declarable; NG6008: standalone components cannot be declared.
  declarations: [PlainClass, StandaloneCmp, LegacyDir],
  // NG6002: only NgModules and standalone types can be imported.
  imports: [NotAModule],
  // NG6003: exports must be declared or imported.
  exports: [NotAModule],
  // NG6009: a standalone component cannot be bootstrapped by an NgModule.
  bootstrap: [StandaloneCmp],
})
export class AppModule {}
```
