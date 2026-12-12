# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["temps.ts"]
}
```

# /temps.ts
```ts
import { Component } from '@angular/core';

// Safe reads whose receivers have side effects need temporaries; upstream
// temporary_variables.ts generates them in every op list, including listeners, track functions
// and arrow functions.
@Component({
  selector: 'temps-cmp',
  template: `
    <button (click)="handle(a?.b()?.c)"></button>
    <button (click)="$safeNavigationMigration(a?.b()?.c)"></button>
    @for (item of items; track item?.id()?.x) {
      {{ item }}
    }
    <span [title]="fn(() => a?.b()?.c)"></span>
    {{ a?.b()?.c }} {{ a?.d()?.e }}
    @for (item of items; track $safeNavigationMigration(item?.id()?.x)) {
      {{ $safeNavigationMigration(item?.f()?.g) }}
    }
    <span [title]="fn(() => $safeNavigationMigration(a?.b()?.c))"></span>
    <div [title]="$safeNavigationMigration(a?.b()?.c)" (click)="$safeNavigationMigration(a?.d()?.e); $safeNavigationMigration(a?.f()?.g)"></div>
  `,
})
export class TempsCmp {
  a: any;
  items: any[] = [];
  fn(x: any) {}
  handle(x: any) {}
}
```
