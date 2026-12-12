# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["app.module.ts"]
}
```

# /app.module.ts

```ts
import {Directive, NgModule} from '@angular/core';

declare function someFn(): unknown;

@Directive({selector: '[dir]', standalone: false})
export class Dir {}

@NgModule({declarations: [Dir], exports: [Dir]})
export class DirModule {}

// NG1010: a literal is not a reference (the position counts references only).
@NgModule({imports: [DirModule, [DirModule], 'x']})
export class StringImportModule {}

// NG1010: `undefined` is not a reference.
@NgModule({exports: [undefined]})
export class UndefinedExportModule {}

// NG1010: a value that cannot be determined statically is not a reference.
@NgModule({declarations: [someFn()]})
export class DynamicDeclarationModule {}

// NG1010: an object literal without `ngModule` is not a reference.
@NgModule({imports: [{providers: []}]})
export class MapImportModule {}
```
