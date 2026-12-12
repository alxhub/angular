# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["targets.component.ts"]
}
```

# /targets.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-targets',
  template: `
    <div (window:resize)="onResize($event)" (document:click)="onClick()" (body:keydown)="onKey($event)"></div>
    <ng-template (window:scroll)="onScroll()"></ng-template>
    @if (show) {
      <span (document:keyup)="onKey($event)"></span>
    }
  `,
  standalone: true,
})
export class TargetsComponent {
  show = true;
  onResize(event: unknown) {}
  onClick() {}
  onKey(event: unknown) {}
  onScroll() {}
}
```
