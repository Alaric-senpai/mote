// SPDX-License-Identifier: GPL-3.0-or-later

/**
 * Renders a page heading and a short note until the page content exists.
 */
export function StubPage({ title }: { title: string }) {
  return (
    <article>
      <h1>{title}</h1>
      <p>This page is not available yet. It will be published with the first release of Mote.</p>
    </article>
  );
}
