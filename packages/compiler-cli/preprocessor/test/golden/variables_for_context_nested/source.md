# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["for_ctx.ts"]
}
```

# /for_ctx.ts
```ts
import { Component } from '@angular/core';

// `@for` context variables ($index, $first, $count, ...) read from a nested `@if` view must be
// resolved through nextContext() in both update blocks and listeners.
@Component({
  selector: 'for-ctx-cmp',
  template: `
    @for (item of items; track item; let i = $index, odd = $odd) {
      @if (show) {
        <span (click)="pick(item, $index, $count, i)">{{ $index }} {{ $first }} {{ $count }} {{ $last }} {{ odd }}</span>
      }
    }
  `,
})
export class ForCtxCmp {
  items: any[] = [];
  show = true;
  pick(...args: any[]) {}
}
```
