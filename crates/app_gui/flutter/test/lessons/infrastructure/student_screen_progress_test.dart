import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/rust/lessons/adapters/progress.dart';

import '../../l10n/localized_app.dart';
import '../student_page.dart';

void main() {
  group('when there is no progress to show', () {
    testWidgets('explains that the student has no instrument yet', (
      tester,
    ) async {
      await pumpProgress(tester, const ProgressDto.noInstrumentAssigned());

      expect(
        find.text(
          'Instrumento ainda não definido para este aluno no SAM. '
          'O progresso não pode ser calculado.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('explains that an unrecognised level has no progress, showing '
        'what SAM wrote', (tester) async {
      await pumpProgress(
        tester,
        const ProgressDto.unknownLevel(rawLevel: 'EXÓTICO'),
      );

      expect(find.text('nível não reconhecido'), findsOneWidget);
      expect(find.text('Valor: EXÓTICO'), findsOneWidget);
      expect(
        find.text('O progresso não pode ser calculado para este nível.'),
        findsOneWidget,
      );
    });

    testWidgets('omits the unrecognised level when SAM wrote none', (
      tester,
    ) async {
      await pumpProgress(tester, const ProgressDto.unknownLevel(rawLevel: ''));

      expect(find.text('nível não reconhecido'), findsOneWidget);
      expect(find.textContaining('Valor:'), findsNothing);
    });

    testWidgets('explains that progress is only for musicians', (tester) async {
      await pumpProgress(tester, const ProgressDto.notAMusician());

      expect(
        find.text(
          'O progresso só é calculado para músicos; '
          'este aluno tem outra função no SAM.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('explains why progress is unavailable, with the details', (
      tester,
    ) async {
      await pumpProgress(
        tester,
        const ProgressDto.unavailable(
          report: ErrorReportDto(
            kind: ErrorKindDto.sessionExpired,
            details: 'Session expired',
          ),
        ),
      );

      expect(
        find.text(
          'Progresso indisponível. Sua sessão expirou. Entre novamente.',
        ),
        findsOneWidget,
      );
      expect(find.text('Detalhes técnicos'), findsOneWidget);
    });

    testWidgets('explains why progress is unavailable in English', (
      tester,
    ) async {
      await pumpProgress(
        tester,
        const ProgressDto.unavailable(
          report: ErrorReportDto(
            kind: ErrorKindDto.sessionExpired,
            details: 'Session expired',
          ),
        ),
        locale: const Locale('en'),
      );

      expect(
        find.text(
          'Progress unavailable. '
          'Your session has expired. Please sign in again.',
        ),
        findsOneWidget,
      );
    });
  });

  group('the progress of a student', () {
    testWidgets('lists every level of the journey by name', (tester) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            for (final level in [
              ProgressionLevelDto.candidate,
              ProgressionLevelDto.practice,
              ProgressionLevelDto.youthService,
              ProgressionLevelDto.officialService,
              ProgressionLevelDto.officialized,
            ])
              checkpoint(level, CheckpointStatusDto.pending),
          ],
        ),
      );

      expect(find.text('Progresso'), findsOneWidget);
      expect(find.text('Candidato(a)'), findsOneWidget);
      expect(find.text('Ensaio'), findsOneWidget);
      expect(find.text('Reunião de Jovens e Menores'), findsOneWidget);
      expect(find.text('Culto Oficial'), findsOneWidget);
      expect(find.text('Oficialização'), findsOneWidget);
    });

    testWidgets('marks achieved, ready and pending checkpoints differently', (
      tester,
    ) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            checkpoint(
              ProgressionLevelDto.practice,
              CheckpointStatusDto.achieved,
            ),
            checkpoint(
              ProgressionLevelDto.officialService,
              CheckpointStatusDto.readyForExam,
            ),
            checkpoint(
              ProgressionLevelDto.officialized,
              CheckpointStatusDto.pending,
            ),
          ],
          nextLevel: ProgressionLevelDto.officialService,
        ),
      );

      expect(achievedMark, findsOneWidget);
      expect(readyForExamMark, findsOneWidget);
      expect(pendingMark, findsOneWidget);
    });

    testWidgets('fills the path only as far as the last achieved level', (
      tester,
    ) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            checkpoint(
              ProgressionLevelDto.practice,
              CheckpointStatusDto.achieved,
            ),
            checkpoint(
              ProgressionLevelDto.officialService,
              CheckpointStatusDto.achieved,
            ),
            checkpoint(
              ProgressionLevelDto.officialized,
              CheckpointStatusDto.pending,
            ),
          ],
          nextLevel: ProgressionLevelDto.officialized,
        ),
      );

      final colors = Theme.of(tester.element(achievedMark.first)).colorScheme;
      expect(pathColoured(colors.primary), findsOneWidget);
      expect(pathColoured(colors.surfaceContainerHighest), findsOneWidget);
    });

    testWidgets('says which checkpoints are ready for the exam in a tooltip', (
      tester,
    ) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            checkpoint(
              ProgressionLevelDto.practice,
              CheckpointStatusDto.achieved,
            ),
            checkpoint(
              ProgressionLevelDto.officialService,
              CheckpointStatusDto.readyForExam,
            ),
          ],
          nextLevel: ProgressionLevelDto.officialService,
        ),
      );

      expect(
        find.byTooltip('Culto Oficial - pronto para a prova'),
        findsOneWidget,
      );
      expect(find.byTooltip('Ensaio'), findsOneWidget);
    });

    testWidgets('shows progress towards the next level while there is one', (
      tester,
    ) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            checkpoint(
              ProgressionLevelDto.youthService,
              CheckpointStatusDto.achieved,
            ),
          ],
          msaRelativePercent: 40,
          methodRelativePercent: 75,
          nextLevel: ProgressionLevelDto.officialService,
        ),
      );

      expect(find.text('Rumo a: Culto Oficial'), findsOneWidget);
      expect(find.text('40%'), findsOneWidget);
      expect(find.text('75%'), findsOneWidget);
      expect(find.text('MSA'), findsOneWidget);
      expect(find.text('Método'), findsOneWidget);
      expect(find.text('Todos os níveis alcançados'), findsNothing);
    });

    testWidgets('names the levels in English', (tester) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            checkpoint(
              ProgressionLevelDto.youthService,
              CheckpointStatusDto.readyForExam,
            ),
          ],
          nextLevel: ProgressionLevelDto.officialService,
        ),
        locale: const Locale('en'),
      );

      expect(find.text('Progress'), findsOneWidget);
      expect(find.text('Youth Meeting'), findsOneWidget);
      expect(
        find.byTooltip('Youth Meeting - ready for the exam'),
        findsOneWidget,
      );
      expect(find.text('Next: Official Service'), findsOneWidget);
    });

    testWidgets('celebrates once every level has been reached', (tester) async {
      await pumpProgress(
        tester,
        assessed(
          checkpoints: [
            checkpoint(
              ProgressionLevelDto.officialized,
              CheckpointStatusDto.achieved,
            ),
          ],
        ),
      );

      expect(find.text('Todos os níveis alcançados'), findsOneWidget);
      expect(celebrationMark, findsOneWidget);
      expect(find.text('MSA'), findsNothing);
      expect(find.text('Método'), findsNothing);
    });
  });
}

Future<void> pumpProgress(
  WidgetTester tester,
  ProgressDto progress, {
  Locale locale = portuguese,
}) => pumpStudent(
  tester,
  states: [loaded(progress: progress)],
  locale: locale,
);

ProgressDto assessed({
  required List<CheckpointDto> checkpoints,
  double msaRelativePercent = 0,
  double methodRelativePercent = 0,
  ProgressionLevelDto? nextLevel,
}) => ProgressDto.assessed(
  assessment: ProgressAssessmentDto(
    checkpoints: checkpoints,
    msaRelativePercent: msaRelativePercent,
    methodRelativePercent: methodRelativePercent,
    nextLevel: nextLevel,
  ),
);

CheckpointDto checkpoint(
  ProgressionLevelDto level,
  CheckpointStatusDto status,
) => CheckpointDto(level: level, status: status);

Finder get achievedMark => find.byIcon(Icons.check_circle);

Finder get readyForExamMark => find.byIcon(Icons.star);

Finder get pendingMark => find.byIcon(Icons.radio_button_unchecked);

Finder get celebrationMark => find.byIcon(Icons.emoji_events);

Finder pathColoured(Color color) => find.byWidgetPredicate(
  (widget) => widget is Container && widget.color == color,
);
