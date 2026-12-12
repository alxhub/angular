# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "es2022",
    "lib": ["es2022", "dom"]
  },
  "angularCompilerOptions": {
    "strictTemplates": true
  },
  "files": ["app.component.ts"]
}
```

# /names.ts
```ts
export const VALUE_INPUT = 'value';
export const CHANGED_OUTPUT = 'changed';
```

# /base.directive.ts
```ts
import { Directive, EventEmitter } from '@angular/core';
import { CHANGED_OUTPUT, VALUE_INPUT } from './names';

@Directive({
  selector: '[base]',
  inputs: [VALUE_INPUT],
  outputs: [CHANGED_OUTPUT],
})
export class BaseDirective {
  value = 0;
  changed = new EventEmitter<number>();
}
```

# /child.directive.ts
```ts
import { Directive } from '@angular/core';
import { BaseDirective } from './base.directive';

@Directive({ selector: '[child]' })
export class ChildDirective extends BaseDirective {}
```

# /app.component.ts
```ts
import { Component } from '@angular/core';
import { ChildDirective } from './child.directive';

@Component({
  selector: 'app-root',
  template: `<div child [value]="1" (changed)="onChanged($event)"></div>`,
  imports: [ChildDirective],
})
export class AppComponent {
  onChanged(value: number) {}
}
```
