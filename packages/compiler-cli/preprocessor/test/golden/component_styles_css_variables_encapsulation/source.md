# /app/themed.component.ts
```ts
import { Component, ViewEncapsulation } from '@angular/core';

const THEME = `
  @property --size {
    syntax: "<length>";
    inherits: true;
    initial-value: 4px;
  }
  .box {
    --gap: 2px;
    --global--brand: teal;
    padding: var(--size) var(--gap, 1px);
    color: var(--global--brand);
    content: "--not-a-variable";
  }
  .box--modifier { margin: 0; }
`;

@Component({
  selector: 'app-none',
  template: '<div class="box">None</div>',
  styles: [THEME],
  encapsulation: ViewEncapsulation.None,
})
export class NoneComponent {}

@Component({
  selector: 'app-shadow',
  template: '<div class="box">Shadow</div>',
  styles: [THEME],
  encapsulation: ViewEncapsulation.ShadowDom,
})
export class ShadowComponent {}

@Component({
  selector: 'app-emulated',
  template: '<div class="box">Emulated</div>',
  styles: [THEME],
})
export class EmulatedComponent {}

@Component({
  selector: 'app-comment-only',
  template: '<div>Only a comment</div>',
  styles: ['/* nothing left once the comment is dropped */'],
})
export class CommentOnlyComponent {}
```

# /tsconfig.json
```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ES2022",
    "moduleResolution": "node"
  },
  "files": [
    "app/themed.component.ts"
  ]
}
```
