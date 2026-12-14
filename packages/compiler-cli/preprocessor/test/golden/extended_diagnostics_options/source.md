# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "angularCompilerOptions": {
    "extendedDiagnostics": {
      "defaultCategory": "error",
      "checks": {
        "invalidBananaInBox": "warning",
        "notARealCheck": "error",
        "unusedLetDeclaration": "info"
      }
    }
  },
  "files": ["app.component.ts"]
}
```

# /app.component.ts

```ts
import {Component, Directive, input} from '@angular/core';

// NG8110 (a `SourceFileValidator` diagnostic): left out, as are the extended template
// diagnostics, since the compiler options have diagnostics (NG4004, NG4005).
const stray = input('x');

@Directive({selector: '[unusedDir]'})
export class UnusedDir {}

@Component({
  selector: 'app-root',
  imports: [UnusedDir],
  template: `
    <input ([value])="name">
    @let unused = 1;
    @for (item of items; track item) {
      <button (click)="() => select(item)">{{ item }}</button>
    }
  `,
})
export class AppComponent {
  name = '';
  items: string[] = [];

  select(item: string) {}
}
```
