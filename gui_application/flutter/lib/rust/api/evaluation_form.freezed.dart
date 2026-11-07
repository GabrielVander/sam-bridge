// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'evaluation_form.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$EvaluationDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EvaluationDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'EvaluationDto()';
}


}

/// @nodoc
class $EvaluationDtoCopyWith<$Res>  {
$EvaluationDtoCopyWith(EvaluationDto _, $Res Function(EvaluationDto) __);
}


/// Adds pattern-matching-related methods to [EvaluationDto].
extension EvaluationDtoPatterns on EvaluationDto {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( EvaluationDto_Test value)?  test,TResult Function( EvaluationDto_MsaConclusion value)?  msaConclusion,required TResult orElse(),}){
final _that = this;
switch (_that) {
case EvaluationDto_Test() when test != null:
return test(_that);case EvaluationDto_MsaConclusion() when msaConclusion != null:
return msaConclusion(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( EvaluationDto_Test value)  test,required TResult Function( EvaluationDto_MsaConclusion value)  msaConclusion,}){
final _that = this;
switch (_that) {
case EvaluationDto_Test():
return test(_that);case EvaluationDto_MsaConclusion():
return msaConclusion(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( EvaluationDto_Test value)?  test,TResult? Function( EvaluationDto_MsaConclusion value)?  msaConclusion,}){
final _that = this;
switch (_that) {
case EvaluationDto_Test() when test != null:
return test(_that);case EvaluationDto_MsaConclusion() when msaConclusion != null:
return msaConclusion(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( TestTypeDto testType,  bool practicalOnly)?  test,TResult Function()?  msaConclusion,required TResult orElse(),}) {final _that = this;
switch (_that) {
case EvaluationDto_Test() when test != null:
return test(_that.testType,_that.practicalOnly);case EvaluationDto_MsaConclusion() when msaConclusion != null:
return msaConclusion();case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( TestTypeDto testType,  bool practicalOnly)  test,required TResult Function()  msaConclusion,}) {final _that = this;
switch (_that) {
case EvaluationDto_Test():
return test(_that.testType,_that.practicalOnly);case EvaluationDto_MsaConclusion():
return msaConclusion();}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( TestTypeDto testType,  bool practicalOnly)?  test,TResult? Function()?  msaConclusion,}) {final _that = this;
switch (_that) {
case EvaluationDto_Test() when test != null:
return test(_that.testType,_that.practicalOnly);case EvaluationDto_MsaConclusion() when msaConclusion != null:
return msaConclusion();case _:
  return null;

}
}

}

/// @nodoc


class EvaluationDto_Test extends EvaluationDto {
  const EvaluationDto_Test({required this.testType, required this.practicalOnly}): super._();
  

 final  TestTypeDto testType;
 final  bool practicalOnly;

/// Create a copy of EvaluationDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EvaluationDto_TestCopyWith<EvaluationDto_Test> get copyWith => _$EvaluationDto_TestCopyWithImpl<EvaluationDto_Test>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EvaluationDto_Test&&(identical(other.testType, testType) || other.testType == testType)&&(identical(other.practicalOnly, practicalOnly) || other.practicalOnly == practicalOnly));
}


@override
int get hashCode {
    return Object.hash(runtimeType,testType,practicalOnly);
}

@override
String toString() {
    return 'EvaluationDto.test(testType: $testType, practicalOnly: $practicalOnly)';
}


}

/// @nodoc
abstract mixin class $EvaluationDto_TestCopyWith<$Res> implements $EvaluationDtoCopyWith<$Res> {
  factory $EvaluationDto_TestCopyWith(EvaluationDto_Test value, $Res Function(EvaluationDto_Test) _then) = _$EvaluationDto_TestCopyWithImpl;
@useResult
$Res call({
 TestTypeDto testType, bool practicalOnly
});




}
/// @nodoc
class _$EvaluationDto_TestCopyWithImpl<$Res>
    implements $EvaluationDto_TestCopyWith<$Res> {
  _$EvaluationDto_TestCopyWithImpl(this._self, this._then);

  final EvaluationDto_Test _self;
  final $Res Function(EvaluationDto_Test) _then;

/// Create a copy of EvaluationDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? testType = null,Object? practicalOnly = null,}) {
  return _then(EvaluationDto_Test(
testType: null == testType ? _self.testType : testType // ignore: cast_nullable_to_non_nullable
as TestTypeDto,practicalOnly: null == practicalOnly ? _self.practicalOnly : practicalOnly // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class EvaluationDto_MsaConclusion extends EvaluationDto {
  const EvaluationDto_MsaConclusion(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EvaluationDto_MsaConclusion);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'EvaluationDto.msaConclusion()';
}


}




/// @nodoc
mixin _$GenerateEvaluationFormOutcomeDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is GenerateEvaluationFormOutcomeDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'GenerateEvaluationFormOutcomeDto()';
}


}

/// @nodoc
class $GenerateEvaluationFormOutcomeDtoCopyWith<$Res>  {
$GenerateEvaluationFormOutcomeDtoCopyWith(GenerateEvaluationFormOutcomeDto _, $Res Function(GenerateEvaluationFormOutcomeDto) __);
}


/// Adds pattern-matching-related methods to [GenerateEvaluationFormOutcomeDto].
extension GenerateEvaluationFormOutcomeDtoPatterns on GenerateEvaluationFormOutcomeDto {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( GenerateEvaluationFormOutcomeDto_Success value)?  success,TResult Function( GenerateEvaluationFormOutcomeDto_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case GenerateEvaluationFormOutcomeDto_Success() when success != null:
return success(_that);case GenerateEvaluationFormOutcomeDto_Failure() when failure != null:
return failure(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( GenerateEvaluationFormOutcomeDto_Success value)  success,required TResult Function( GenerateEvaluationFormOutcomeDto_Failure value)  failure,}){
final _that = this;
switch (_that) {
case GenerateEvaluationFormOutcomeDto_Success():
return success(_that);case GenerateEvaluationFormOutcomeDto_Failure():
return failure(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( GenerateEvaluationFormOutcomeDto_Success value)?  success,TResult? Function( GenerateEvaluationFormOutcomeDto_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case GenerateEvaluationFormOutcomeDto_Success() when success != null:
return success(_that);case GenerateEvaluationFormOutcomeDto_Failure() when failure != null:
return failure(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String fileName,  Uint8List pdfBytes)?  success,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case GenerateEvaluationFormOutcomeDto_Success() when success != null:
return success(_that.fileName,_that.pdfBytes);case GenerateEvaluationFormOutcomeDto_Failure() when failure != null:
return failure(_that.report);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String fileName,  Uint8List pdfBytes)  success,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case GenerateEvaluationFormOutcomeDto_Success():
return success(_that.fileName,_that.pdfBytes);case GenerateEvaluationFormOutcomeDto_Failure():
return failure(_that.report);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String fileName,  Uint8List pdfBytes)?  success,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case GenerateEvaluationFormOutcomeDto_Success() when success != null:
return success(_that.fileName,_that.pdfBytes);case GenerateEvaluationFormOutcomeDto_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class GenerateEvaluationFormOutcomeDto_Success extends GenerateEvaluationFormOutcomeDto {
  const GenerateEvaluationFormOutcomeDto_Success({required this.fileName, required this.pdfBytes}): super._();
  

 final  String fileName;
 final  Uint8List pdfBytes;

/// Create a copy of GenerateEvaluationFormOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$GenerateEvaluationFormOutcomeDto_SuccessCopyWith<GenerateEvaluationFormOutcomeDto_Success> get copyWith => _$GenerateEvaluationFormOutcomeDto_SuccessCopyWithImpl<GenerateEvaluationFormOutcomeDto_Success>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is GenerateEvaluationFormOutcomeDto_Success&&(identical(other.fileName, fileName) || other.fileName == fileName)&&const DeepCollectionEquality().equals(other.pdfBytes, pdfBytes));
}


@override
int get hashCode {
    return Object.hash(runtimeType,fileName,const DeepCollectionEquality().hash(pdfBytes));
}

@override
String toString() {
    return 'GenerateEvaluationFormOutcomeDto.success(fileName: $fileName, pdfBytes: $pdfBytes)';
}


}

/// @nodoc
abstract mixin class $GenerateEvaluationFormOutcomeDto_SuccessCopyWith<$Res> implements $GenerateEvaluationFormOutcomeDtoCopyWith<$Res> {
  factory $GenerateEvaluationFormOutcomeDto_SuccessCopyWith(GenerateEvaluationFormOutcomeDto_Success value, $Res Function(GenerateEvaluationFormOutcomeDto_Success) _then) = _$GenerateEvaluationFormOutcomeDto_SuccessCopyWithImpl;
@useResult
$Res call({
 String fileName, Uint8List pdfBytes
});




}
/// @nodoc
class _$GenerateEvaluationFormOutcomeDto_SuccessCopyWithImpl<$Res>
    implements $GenerateEvaluationFormOutcomeDto_SuccessCopyWith<$Res> {
  _$GenerateEvaluationFormOutcomeDto_SuccessCopyWithImpl(this._self, this._then);

  final GenerateEvaluationFormOutcomeDto_Success _self;
  final $Res Function(GenerateEvaluationFormOutcomeDto_Success) _then;

/// Create a copy of GenerateEvaluationFormOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? fileName = null,Object? pdfBytes = null,}) {
  return _then(GenerateEvaluationFormOutcomeDto_Success(
fileName: null == fileName ? _self.fileName : fileName // ignore: cast_nullable_to_non_nullable
as String,pdfBytes: null == pdfBytes ? _self.pdfBytes : pdfBytes // ignore: cast_nullable_to_non_nullable
as Uint8List,
  ));
}


}

/// @nodoc


class GenerateEvaluationFormOutcomeDto_Failure extends GenerateEvaluationFormOutcomeDto {
  const GenerateEvaluationFormOutcomeDto_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of GenerateEvaluationFormOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$GenerateEvaluationFormOutcomeDto_FailureCopyWith<GenerateEvaluationFormOutcomeDto_Failure> get copyWith => _$GenerateEvaluationFormOutcomeDto_FailureCopyWithImpl<GenerateEvaluationFormOutcomeDto_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is GenerateEvaluationFormOutcomeDto_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'GenerateEvaluationFormOutcomeDto.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $GenerateEvaluationFormOutcomeDto_FailureCopyWith<$Res> implements $GenerateEvaluationFormOutcomeDtoCopyWith<$Res> {
  factory $GenerateEvaluationFormOutcomeDto_FailureCopyWith(GenerateEvaluationFormOutcomeDto_Failure value, $Res Function(GenerateEvaluationFormOutcomeDto_Failure) _then) = _$GenerateEvaluationFormOutcomeDto_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$GenerateEvaluationFormOutcomeDto_FailureCopyWithImpl<$Res>
    implements $GenerateEvaluationFormOutcomeDto_FailureCopyWith<$Res> {
  _$GenerateEvaluationFormOutcomeDto_FailureCopyWithImpl(this._self, this._then);

  final GenerateEvaluationFormOutcomeDto_Failure _self;
  final $Res Function(GenerateEvaluationFormOutcomeDto_Failure) _then;

/// Create a copy of GenerateEvaluationFormOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(GenerateEvaluationFormOutcomeDto_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

/// @nodoc
mixin _$SuggestTestTypeOutcomeDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SuggestTestTypeOutcomeDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'SuggestTestTypeOutcomeDto()';
}


}

/// @nodoc
class $SuggestTestTypeOutcomeDtoCopyWith<$Res>  {
$SuggestTestTypeOutcomeDtoCopyWith(SuggestTestTypeOutcomeDto _, $Res Function(SuggestTestTypeOutcomeDto) __);
}


/// Adds pattern-matching-related methods to [SuggestTestTypeOutcomeDto].
extension SuggestTestTypeOutcomeDtoPatterns on SuggestTestTypeOutcomeDto {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( SuggestTestTypeOutcomeDto_Success value)?  success,TResult Function( SuggestTestTypeOutcomeDto_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case SuggestTestTypeOutcomeDto_Success() when success != null:
return success(_that);case SuggestTestTypeOutcomeDto_Failure() when failure != null:
return failure(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( SuggestTestTypeOutcomeDto_Success value)  success,required TResult Function( SuggestTestTypeOutcomeDto_Failure value)  failure,}){
final _that = this;
switch (_that) {
case SuggestTestTypeOutcomeDto_Success():
return success(_that);case SuggestTestTypeOutcomeDto_Failure():
return failure(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( SuggestTestTypeOutcomeDto_Success value)?  success,TResult? Function( SuggestTestTypeOutcomeDto_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case SuggestTestTypeOutcomeDto_Success() when success != null:
return success(_that);case SuggestTestTypeOutcomeDto_Failure() when failure != null:
return failure(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( TestTypeDto? testType)?  success,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case SuggestTestTypeOutcomeDto_Success() when success != null:
return success(_that.testType);case SuggestTestTypeOutcomeDto_Failure() when failure != null:
return failure(_that.report);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( TestTypeDto? testType)  success,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case SuggestTestTypeOutcomeDto_Success():
return success(_that.testType);case SuggestTestTypeOutcomeDto_Failure():
return failure(_that.report);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( TestTypeDto? testType)?  success,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case SuggestTestTypeOutcomeDto_Success() when success != null:
return success(_that.testType);case SuggestTestTypeOutcomeDto_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class SuggestTestTypeOutcomeDto_Success extends SuggestTestTypeOutcomeDto {
  const SuggestTestTypeOutcomeDto_Success({this.testType}): super._();
  

 final  TestTypeDto? testType;

/// Create a copy of SuggestTestTypeOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SuggestTestTypeOutcomeDto_SuccessCopyWith<SuggestTestTypeOutcomeDto_Success> get copyWith => _$SuggestTestTypeOutcomeDto_SuccessCopyWithImpl<SuggestTestTypeOutcomeDto_Success>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SuggestTestTypeOutcomeDto_Success&&(identical(other.testType, testType) || other.testType == testType));
}


@override
int get hashCode {
    return Object.hash(runtimeType,testType);
}

@override
String toString() {
    return 'SuggestTestTypeOutcomeDto.success(testType: $testType)';
}


}

/// @nodoc
abstract mixin class $SuggestTestTypeOutcomeDto_SuccessCopyWith<$Res> implements $SuggestTestTypeOutcomeDtoCopyWith<$Res> {
  factory $SuggestTestTypeOutcomeDto_SuccessCopyWith(SuggestTestTypeOutcomeDto_Success value, $Res Function(SuggestTestTypeOutcomeDto_Success) _then) = _$SuggestTestTypeOutcomeDto_SuccessCopyWithImpl;
@useResult
$Res call({
 TestTypeDto? testType
});




}
/// @nodoc
class _$SuggestTestTypeOutcomeDto_SuccessCopyWithImpl<$Res>
    implements $SuggestTestTypeOutcomeDto_SuccessCopyWith<$Res> {
  _$SuggestTestTypeOutcomeDto_SuccessCopyWithImpl(this._self, this._then);

  final SuggestTestTypeOutcomeDto_Success _self;
  final $Res Function(SuggestTestTypeOutcomeDto_Success) _then;

/// Create a copy of SuggestTestTypeOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? testType = freezed,}) {
  return _then(SuggestTestTypeOutcomeDto_Success(
testType: freezed == testType ? _self.testType : testType // ignore: cast_nullable_to_non_nullable
as TestTypeDto?,
  ));
}


}

/// @nodoc


class SuggestTestTypeOutcomeDto_Failure extends SuggestTestTypeOutcomeDto {
  const SuggestTestTypeOutcomeDto_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of SuggestTestTypeOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SuggestTestTypeOutcomeDto_FailureCopyWith<SuggestTestTypeOutcomeDto_Failure> get copyWith => _$SuggestTestTypeOutcomeDto_FailureCopyWithImpl<SuggestTestTypeOutcomeDto_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SuggestTestTypeOutcomeDto_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'SuggestTestTypeOutcomeDto.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $SuggestTestTypeOutcomeDto_FailureCopyWith<$Res> implements $SuggestTestTypeOutcomeDtoCopyWith<$Res> {
  factory $SuggestTestTypeOutcomeDto_FailureCopyWith(SuggestTestTypeOutcomeDto_Failure value, $Res Function(SuggestTestTypeOutcomeDto_Failure) _then) = _$SuggestTestTypeOutcomeDto_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$SuggestTestTypeOutcomeDto_FailureCopyWithImpl<$Res>
    implements $SuggestTestTypeOutcomeDto_FailureCopyWith<$Res> {
  _$SuggestTestTypeOutcomeDto_FailureCopyWithImpl(this._self, this._then);

  final SuggestTestTypeOutcomeDto_Failure _self;
  final $Res Function(SuggestTestTypeOutcomeDto_Failure) _then;

/// Create a copy of SuggestTestTypeOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(SuggestTestTypeOutcomeDto_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
