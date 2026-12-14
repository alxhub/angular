# /bin/pkg/tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "es2022",
    "module": "es2022",
    "moduleResolution": "node",
    "rootDirs": ["../..", "../../bin"]
  },
  "angularCompilerOptions": {
    "annotateForClosureCompiler": true,
    "forbidOrphanComponents": true
  },
  "files": ["../../pkg/demo.ts"]
}
```

# /pkg/demo.ts
```ts
import {Component, Directive, Injectable, Input, NgModule, Pipe, PipeTransform} from '@angular/core';

export interface Link {
  path: string;
  label: string;
}

@Injectable({providedIn: 'root'})
export class LinkService {
  links: Link[] = [];
}

@Directive({selector: '[navItem]'})
export class NavItem {
  @Input() navItem = '';
}

@Pipe({name: 'shout'})
export class ShoutPipe implements PipeTransform {
  transform(value: string): string {
    return value.toUpperCase();
  }
}

@Component({
  selector: 'demo',
  templateUrl: './demo.ng.html',
  imports: [NavItem, ShoutPipe],
})
export class Demo {
  links: Link[] = [];
}

@Component({
  selector: 'demo-controls',
  template: `
    <span class="title"
          i18n>Controls</span>
    <button [title]="label">
      {{label}}
    </button>
  `,
})
export class DemoControls {
  label = 'Toggle';
}

@NgModule({imports: [Demo, DemoControls]})
export class DemoModule {}
```

# /pkg/demo.ng.html
```html
<nav>
  @for (link of links; track link.path) {
    <a [navItem]="link.path"
       class="item">
      {{link.label | shout}}
    </a>
  }
</nav>
<p i18n>Pick a demo</p>
```
