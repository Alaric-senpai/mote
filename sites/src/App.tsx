// SPDX-License-Identifier: GPL-3.0-or-later

import { Route, Routes } from "react-router";
import { Layout } from "./components/Layout";
import { StubPage } from "./components/StubPage";

/**
 * The website route table. Each route renders a stub until the matching page
 * content is written.
 */
export function App() {
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route index element={<StubPage title="Mote" />} />
        <Route path="features" element={<StubPage title="Features" />} />
        <Route
          path="features/worktrees"
          element={<StubPage title="Worktrees" />}
        />
        <Route
          path="features/accounts"
          element={<StubPage title="Accounts and providers" />}
        />
        <Route
          path="features/workspaces"
          element={<StubPage title="Workspaces and terminal" />}
        />
        <Route path="compare" element={<StubPage title="Compare" />} />
        <Route path="download" element={<StubPage title="Download" />} />
        <Route path="pricing" element={<StubPage title="Pricing" />} />
        <Route path="docs" element={<StubPage title="Documentation" />} />
        <Route path="docs/*" element={<StubPage title="Documentation" />} />
        <Route path="changelog" element={<StubPage title="Changelog" />} />
        <Route path="roadmap" element={<StubPage title="Roadmap" />} />
        <Route path="open-source" element={<StubPage title="Open source" />} />
        <Route
          path="faq"
          element={<StubPage title="Frequently asked questions" />}
        />
        <Route path="blog" element={<StubPage title="Blog" />} />
        <Route path="blog/:slug" element={<StubPage title="Blog post" />} />
        <Route
          path="privacy"
          element={<StubPage title="Privacy and security" />}
        />
        <Route path="terms" element={<StubPage title="Terms" />} />
        <Route path="legal/*" element={<StubPage title="Legal" />} />
        <Route path="*" element={<StubPage title="Page not found" />} />
      </Route>
    </Routes>
  );
}
