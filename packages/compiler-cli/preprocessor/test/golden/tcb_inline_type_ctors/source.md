# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "ES2022",
    "module": "es2022",
    "moduleResolution": "bundler",
    "experimentalDecorators": true,
    "skipLibCheck": true
  },
  "files": [
    "local-bound.ts",
    "local-default.ts",
    "unexported-directive.ts",
    "bound-directive.ts",
    "cross-file.ts"
  ]
}
```

# /local-bound.ts
```ts
// A generic directive whose bound references a type the file does not export, used by a
// component of the same file: the type constructor can only be written where `Shape` is in scope.
import { Component, Directive, Input } from '@angular/core';

interface Shape {
  id: number;
}

@Directive({ selector: '[shapeDir]', standalone: true })
export class ShapeDirective<T extends Shape> {
  @Input() shape!: T;
  @Input() fallback: T | null = null;
}

@Component({
  selector: 'app-local-bound',
  standalone: true,
  imports: [ShapeDirective],
  template: `<div shapeDir [shape]="item"></div>
<div shapeDir [shape]="item" [fallback]="null"></div>`,
})
export class LocalBoundComponent {
  item = { id: 1, label: 'one' };
}
```

# /local-default.ts
```ts
// Bounds and defaults that reference local types, and a signal input.
import { Component, Directive, input } from '@angular/core';

type Fallback = { label: string };
interface Keyed {
  key: string;
}

@Directive({ selector: '[keyedDir]', standalone: true })
export class KeyedDirective<T extends Keyed = Keyed & Fallback, U = Fallback> {
  value = input.required<T>();
  extra = input<U>();
}

@Component({
  selector: 'app-local-default',
  standalone: true,
  imports: [KeyedDirective],
  template: `<span keyedDir [value]="entry" [extra]="{ label: 'x' }"></span>`,
})
export class LocalDefaultComponent {
  entry = { key: 'k', size: 2 };
}
```

# /unexported-directive.ts
```ts
// A generic directive the file does not export at all.
import { Component, Directive, Input } from '@angular/core';

@Directive({ selector: '[pickDir]', standalone: true })
class PickDirective<T extends string> {
  @Input() pick!: T;
}

@Component({
  selector: 'app-unexported-directive',
  standalone: true,
  imports: [PickDirective],
  template: `<p pickDir pick="left"></p>`,
})
export class UnexportedDirectiveComponent {}
```

# /bound-directive.ts
```ts
// The directive of `cross-file.ts`: its bound references a type this file does not export.
import { Directive, Input } from '@angular/core';

interface Labelled {
  label: string;
}

@Directive({ selector: '[labelDir]', standalone: true })
export class LabelDirective<T extends Labelled> {
  @Input() labelled!: T;
}
```

# /cross-file.ts
```ts
// A component using a generic directive of another file whose bound is not exported there: no
// type constructor can be written in this file's type-checking code.
import { Component } from '@angular/core';
import { LabelDirective } from './bound-directive';

@Component({
  selector: 'app-cross-file',
  standalone: true,
  imports: [LabelDirective],
  template: `<b labelDir [labelled]="thing"></b>`,
})
export class CrossFileComponent {
  thing = { label: 'l', extra: true };
}
```
