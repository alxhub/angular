# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["host.ts"]
}
```

# /host.ts
```ts
import { Component, Directive, HostBinding, HostListener } from '@angular/core';

// Host bindings compile as a host binding job: safe reads, pure functions for literals,
// styling, attributes, listeners with global targets, and static attributes.
@Directive({
  selector: '[hostJob]',
  host: {
    'role': 'button',
    'class': 'base other',
    'style': 'display: block; color: red',
    '[title]': 'user?.name',
    '[attr.data-items]': '[first, second]',
    '[attr.aria-label]': 'label',
    '[aria-describedby]': 'describedBy',
    '[style]': '{width: width}',
    '[class]': 'classes',
    '[style.height.px]': 'height',
    '[class.active]': 'isActive',
    '[tabindex]': 'index',
    '(click)': 'onClick($event); track()',
    '(window:resize)': 'onResize()',
    '(document:keydown.escape)': 'close()',
  },
})
export class HostJobDirective {
  user: {name: string} | null = null;
  first = 1;
  second = 2;
  label = '';
  describedBy = '';
  width = 0;
  classes = '';
  height = 0;
  isActive = false;
  index = 0;

  @HostBinding('attr.data-state') state = 'idle';
  @HostBinding('is-busy') busy = false;
  @HostBinding('class.is-a') ['is-a'] = true;

  @HostListener('focus', ['$event.target', '"literal"'])
  onFocus(target: unknown, literal: string) {}

  onClick(event: Event) {}
  track() {}
  onResize() {}
  close() {}
}

// Security-sensitive host bindings: the sanitizer depends on the elements the selector can
// match (an `<a>` host makes `href` a URL; an unknown host defers to the runtime).
@Directive({
  selector: 'a[secureLink]',
  host: {'[href]': 'url', '[innerHtml]': 'html', '[attr.style]': 'css'},
})
export class SecureLinkDirective {
  url = '';
  html = '';
  css = '';
}

@Directive({
  selector: '[anyHost]',
  host: {'[href]': 'url', '[attr.src]': 'url', '[srcdoc]': 'html'},
})
export class AnyHostDirective {
  url = '';
  html = '';
}

// Animations on a component host: legacy triggers become synthetic host bindings and
// `animate.*` bindings become animation instructions.
@Component({
  selector: 'animated-host',
  template: '',
  host: {
    '[@fade]': 'state',
    '(@fade.done)': 'onDone($event)',
    'animate.enter': 'enter-class',
    '[animate.leave]': 'leaveClass',
    '(animate.leave)': 'onLeave($event)',
  },
})
export class AnimatedHostComponent {
  state = 'in';
  leaveClass = 'out';
  onDone(event: unknown) {}
  onLeave(event: unknown) {}
}
```
