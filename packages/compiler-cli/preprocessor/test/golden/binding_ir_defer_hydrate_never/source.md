# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["defer_never.ts"]
}
```

# /defer_never.ts
```ts
import { Component } from '@angular/core';

// `never` is only a `hydrate` trigger; the block still gets the default `idle` trigger.
@Component({
  selector: 'defer-never-cmp',
  template: `
    @defer (hydrate never) {
      <p>never hydrated</p>
    }
    @defer (on immediate; hydrate never) {
      <p>immediate</p>
    } @placeholder {
      <span>placeholder</span>
    }
  `,
})
export class DeferNeverCmp {}
```
