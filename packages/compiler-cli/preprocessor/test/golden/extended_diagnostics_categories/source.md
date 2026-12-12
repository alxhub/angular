# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "angularCompilerOptions": {
    "unusedStandaloneImports": "error",
    "extendedDiagnostics": {
      "defaultCategory": "error",
      "checks": {
        "invalidBananaInBox": "warning",
        "unusedLetDeclaration": "suppress",
        "unusedStandaloneImports": "suppress"
      }
    }
  },
  "files": ["app.component.ts"]
}
```

# /app.component.ts

```ts
// Ünïcödé before the component: its file's offsets differ from the template's.
import {Component, Directive, signal} from '@angular/core';

@Directive({selector: '[usedDir]'})
export class UsedDir {}

@Directive({selector: '[unusedDir]'})
export class UnusedDir {}

@Component({
  selector: 'app-root',
  imports: [UsedDir, UnusedDir],
  templateUrl: './app.component.html',
})
export class AppComponent {
  name = '';
  count = signal(0);
  items: string[] = [];
  a: string | null = null;
  b = '';
}

@Component({
  selector: 'app-inline',
  template: `
    <div usedDir [style.width]="100" [attr.width.px]="1" class.active="true"></div>
    @defer (on immediate; prefetch on idle) { deferred }
    <button (click)="() => go()">go</button>
  `,
})
export class InlineComponent {
  go() {}
}
```

# /app.component.html

```html
<p>Grüße 😊</p>
<input ([value])="name" usedDir>
@let unused = 1;
{{ count }} {{ a ?? b || name }}
@for (item of items; track item) {
  <button (click)="$index = 1">{{ item }}</button>
}
<div ngSkipHydration="false"></div>
```
