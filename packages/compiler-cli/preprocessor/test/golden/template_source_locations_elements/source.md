# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "angularCompilerOptions": {
    "enableTemplateSourceLocations": true
  },
  "files": ["locations.component.ts", "external.component.ts"]
}
```

# /locations.component.ts
```ts
import { Component } from '@angular/core';

// Only element ops get a location: void elements (`ɵɵelement`) do, `<ng-container>` and
// `<ng-template>` do not, while elements inside a template view are reported by that view.
// Offsets and columns are in UTF-16 code units of this file, so the astral character in the
// comment-like text before `<b>` counts as two.
@Component({
  selector: 'locations-cmp',
  template: `
    <input type="text"><br/>
    <ng-container><i>in container</i></ng-container>
    <ng-template #tpl><em>in template</em></ng-template>
    <p>😀 <b>astral</b></p>
    <svg><circle r="1"></circle></svg>
    @for (item of items; track item) {
      <li>{{ item }}</li>
    } @empty {
      <span>none</span>
    }
  `,
})
export class LocationsCmp {
  items = [1, 2];
}
```

# /external.component.ts
```ts
import { Component } from '@angular/core';

// No elements at all: no `ɵɵattachSourceLocations` call.
@Component({
  selector: 'text-only-cmp',
  templateUrl: './text-only.component.html',
})
export class TextOnlyCmp {}
```

# /text-only.component.html
```html
just text <ng-container>and a container</ng-container>
```
