# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["optimize.ts"]
}
```

# /optimize.ts
```ts
import { Component } from '@angular/core';

// variable_optimization.ts: single-use variables are inlined, unused ones removed, and fences
// (restoreView/nextContext/side effects) prevent reordering across them.
@Component({
  selector: 'inline-cmp',
  template: `
    <ng-template let-a let-b="bee" let-unused="u">
      {{ a }} {{ b }} {{ b }}
    </ng-template>
  `,
})
export class InlineCmp {}

@Component({
  selector: 'fence-cmp',
  template: `
    @for (item of items; track $index) {
      @if (item.show) {
        <button (click)="first(item); second($index, item)">{{ item.name }}</button>
        <button (click)="other()"></button>
      }
    }
  `,
})
export class FenceCmp {
  items: any[] = [];
  first(x: any) {}
  second(...args: any[]) {}
  other() {}
}

@Component({
  selector: 'always-inline-cmp',
  template: `
    @if (value; as v) {
      {{ v }} {{ v }}
      <button (click)="use(v)"></button>
    }
    @for (item of items; track item; let e = $even) {
      {{ e }} {{ $odd }}
    }
  `,
})
export class AlwaysInlineCmp {
  value: any;
  items: any[] = [];
  use(v: any) {}
}

@Component({
  selector: 'let-fence-cmp',
  template: `
    @let a = compute();
    @let b = a + 1;
    @if (show) {
      <button (click)="use(a, b)">{{ b }}</button>
    }
    <span>{{ a }}</span>
  `,
})
export class LetFenceCmp {
  show = true;
  compute() {
    return 1;
  }
  use(...args: any[]) {}
}
```
