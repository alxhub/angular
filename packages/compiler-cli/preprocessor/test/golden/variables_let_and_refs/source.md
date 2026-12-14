# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["let_refs.ts"]
}
```

# /let_refs.ts
```ts
import { Component, Pipe } from '@angular/core';

@Pipe({ name: 'double' })
export class DoublePipe {
  transform(v: number) {
    return v * 2;
  }
}

// `@let` declarations and local references read from nested views and listeners
// (upstream generate_local_let_references.ts, local_refs.ts, store_let_optimization.ts).
@Component({
  selector: 'let-refs-cmp',
  imports: [DoublePipe],
  template: `
    @let unused = compute();
    @let piped = value | double;
    @let onlyInListener = value + 1;
    <input #name />
    @if (show) {
      @for (item of items; track item) {
        <button (click)="use(item, piped, onlyInListener, name.value, $index)">
          {{ piped }} {{ name.value }} {{ item }}
        </button>
        <ng-template #inner let-x>{{ x }} {{ item }} {{ piped }}</ng-template>
        <span>{{ inner }}</span>
      }
    }
    @switch (mode) {
      @case ('a') {
        @let caseLet = value * 3;
        <span (click)="use(caseLet)">{{ caseLet }}</span>
      }
      @default {
        {{ piped }}
      }
    }
  `,
})
export class LetRefsCmp {
  value = 1;
  show = true;
  mode = 'a';
  items: number[] = [];
  compute() {
    return 1;
  }
  use(...args: any[]) {}
}
```
