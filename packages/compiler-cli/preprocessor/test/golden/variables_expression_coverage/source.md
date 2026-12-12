# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["coverage.ts"]
}
```

# /coverage.ts
```ts
import { Component } from '@angular/core';

// Phases visit every op with expressions (upstream transformExpressionsInOp), including the
// repeater collection/track and defer prefetch/hydrate `when` conditions.
@Component({
  selector: 'coverage-cmp',
  template: `
    @for (item of a?.b?.items; track item?.id) {
      {{ item }}
    }
    @defer (on idle; prefetch when a?.b; hydrate when a?.c) {
      hi
    }
  `,
})
export class CoverageCmp {
  a: any;
}
```
