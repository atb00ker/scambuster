import notFoundIllustration from "@web/assets/images/page-not-found.svg";
import { ButtonLink } from "@web/components/Button/Button";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import { PageTitle } from "@web/components/Layout/PageTitle";
import path from "@web/routes/path";
import type { FC } from "react";

const NotFoundPage: FC = () => (
  <CenteredPage>
    <PageTitle page="Page Not Found" />
    <img src={notFoundIllustration} alt="" className="mx-auto mb-8 h-48 w-auto sm:h-64" />
    <h1 className="page-title">Page Not Found</h1>
    <p className="mt-3 text-muted">This page does not exist or has moved.</p>
    <ButtonLink to={path.report} className="mt-6">
      Report A Link
    </ButtonLink>
  </CenteredPage>
);

export default NotFoundPage;
