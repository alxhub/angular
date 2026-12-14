# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["shadow.ts"]
}
```

# /shadow.ts
```ts
import { Component } from '@angular/core';

// A template variable that shadows a same-named variable from a parent view must get its own
// semantic variable (upstream generate_variables/resolve_names), never a duplicate const.
@Component({
  selector: 'shadow-template-cmp',
  template: `<ng-template let-a><ng-template let-a="b">{{ a }}</ng-template></ng-template>`,
})
export class ShadowTemplateCmp {}

@Component({
  selector: 'shadow-for-cmp',
  template: `
    @for (item of items; track item) {
      @for (item of item.children; track item) {
        {{ item }}
      }
    }
  `,
})
export class ShadowForCmp {
  items: any[] = [];
}

@Component({
  selector: 'shadow-let-cmp',
  template: `
    @let x = value;
    <ng-template let-x>{{ x }}</ng-template>
    {{ x }}
  `,
})
export class ShadowLetCmp {
  value = 1;
}
```
