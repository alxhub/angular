# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "angularCompilerOptions": {
    "_enableHmr": true,
    "extendedDiagnostics": {
      "checks": {
        "unusedStandaloneImports": "suppress"
      }
    }
  },
  "files": ["app.component.ts", "child.component.ts", "highlight.directive.ts", "tokens.ts"]
}
```

# /tokens.ts
```ts
import { InjectionToken } from '@angular/core';

export const APP_NAME = new InjectionToken<string>('APP_NAME');
```

# /child.component.ts
```ts
import { Component, Input } from '@angular/core';

@Component({
  selector: 'app-child',
  template: '<span>{{ label }}</span>',
})
export class ChildComponent {
  @Input() label = '';
}
```

# /highlight.directive.ts
```ts
import { Directive } from '@angular/core';

@Directive({
  selector: '[appHighlight]',
})
export class HighlightDirective {}
```

# /app.component.ts
```ts
import { Component, inject } from '@angular/core';
import { ChildComponent } from './child.component';
import { HighlightDirective } from './highlight.directive';
import { APP_NAME } from './tokens';

const enum Size {
  Small = 'small',
  Large = 'large',
}

const DEFAULT_LABEL = 'hello';

function labelFactory() {
  return DEFAULT_LABEL;
}

class Unrelated {}

// `HighlightDirective` is not used by the template, but HMR keeps every dependency in scope.
@Component({
  selector: 'app-root',
  imports: [ChildComponent, HighlightDirective],
  providers: [
    { provide: APP_NAME, useFactory: labelFactory },
    { provide: 'size', useValue: Size.Large },
  ],
  template: '<app-child [label]="name"></app-child>',
})
export class AppComponent {
  name = inject(APP_NAME);
}

new Unrelated();
```
