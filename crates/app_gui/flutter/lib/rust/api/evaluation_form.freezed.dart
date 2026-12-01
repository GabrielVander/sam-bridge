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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( TestTypeDto testType,  bool practicalOnly,  String methodName)?  test,TResult Function()?  msaConclusion,required TResult orElse(),}) {final _that = this;
switch (_that) {
case EvaluationDto_Test() when test != null:
return test(_that.testType,_that.practicalOnly,_that.methodName);case EvaluationDto_MsaConclusion() when msaConclusion != null:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( TestTypeDto testType,  bool practicalOnly,  String methodName)  test,required TResult Function()  msaConclusion,}) {final _that = this;
switch (_that) {
case EvaluationDto_Test():
return test(_that.testType,_that.practicalOnly,_that.methodName);case EvaluationDto_MsaConclusion():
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( TestTypeDto testType,  bool practicalOnly,  String methodName)?  test,TResult? Function()?  msaConclusion,}) {final _that = this;
switch (_that) {
case EvaluationDto_Test() when test != null:
return test(_that.testType,_that.practicalOnly,_that.methodName);case EvaluationDto_MsaConclusion() when msaConclusion != null:
return msaConclusion();case _:
  return null;

}
}

}

/// @nodoc


class EvaluationDto_Test extends EvaluationDto {
  const EvaluationDto_Test({required this.testType, required this.practicalOnly, required this.methodName}): super._();
  

 final  TestTypeDto testType;
 final  bool practicalOnly;
 final  String methodName;

/// Create a copy of EvaluationDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EvaluationDto_TestCopyWith<EvaluationDto_Test> get copyWith => _$EvaluationDto_TestCopyWithImpl<EvaluationDto_Test>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EvaluationDto_Test&&(identical(other.testType, testType) || other.testType == testType)&&(identical(other.practicalOnly, practicalOnly) || other.practicalOnly == practicalOnly)&&(identical(other.methodName, methodName) || other.methodName == methodName));
}


@override
int get hashCode {
    return Object.hash(runtimeType,testType,practicalOnly,methodName);
}

@override
String toString() {
    return 'EvaluationDto.test(testType: $testType, practicalOnly: $practicalOnly, methodName: $methodName)';
}


}

/// @nodoc
abstract mixin class $EvaluationDto_TestCopyWith<$Res> implements $EvaluationDtoCopyWith<$Res> {
  factory $EvaluationDto_TestCopyWith(EvaluationDto_Test value, $Res Function(EvaluationDto_Test) _then) = _$EvaluationDto_TestCopyWithImpl;
@useResult
$Res call({
 TestTypeDto testType, bool practicalOnly, String methodName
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
@pragma('vm:prefer-inline') $Res call({Object? testType = null,Object? practicalOnly = null,Object? methodName = null,}) {
  return _then(EvaluationDto_Test(
testType: null == testType ? _self.testType : testType // ignore: cast_nullable_to_non_nullable
as TestTypeDto,practicalOnly: null == practicalOnly ? _self.practicalOnly : practicalOnly // ignore: cast_nullable_to_non_nullable
as bool,methodName: null == methodName ? _self.methodName : methodName // ignore: cast_nullable_to_non_nullable
as String,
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
mixin _$SuggestEvaluationDefaultsOutcomeDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SuggestEvaluationDefaultsOutcomeDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'SuggestEvaluationDefaultsOutcomeDto()';
}


}

/// @nodoc
class $SuggestEvaluationDefaultsOutcomeDtoCopyWith<$Res>  {
$SuggestEvaluationDefaultsOutcomeDtoCopyWith(SuggestEvaluationDefaultsOutcomeDto _, $Res Function(SuggestEvaluationDefaultsOutcomeDto) __);
}


/// Adds pattern-matching-related methods to [SuggestEvaluationDefaultsOutcomeDto].
extension SuggestEvaluationDefaultsOutcomeDtoPatterns on SuggestEvaluationDefaultsOutcomeDto {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( SuggestEvaluationDefaultsOutcomeDto_Success value)?  success,TResult Function( SuggestEvaluationDefaultsOutcomeDto_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case SuggestEvaluationDefaultsOutcomeDto_Success() when success != null:
return success(_that);case SuggestEvaluationDefaultsOutcomeDto_Failure() when failure != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( SuggestEvaluationDefaultsOutcomeDto_Success value)  success,required TResult Function( SuggestEvaluationDefaultsOutcomeDto_Failure value)  failure,}){
final _that = this;
switch (_that) {
case SuggestEvaluationDefaultsOutcomeDto_Success():
return success(_that);case SuggestEvaluationDefaultsOutcomeDto_Failure():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( SuggestEvaluationDefaultsOutcomeDto_Success value)?  success,TResult? Function( SuggestEvaluationDefaultsOutcomeDto_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case SuggestEvaluationDefaultsOutcomeDto_Success() when success != null:
return success(_that);case SuggestEvaluationDefaultsOutcomeDto_Failure() when failure != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( TestTypeDto? testType,  String? methodName)?  success,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case SuggestEvaluationDefaultsOutcomeDto_Success() when success != null:
return success(_that.testType,_that.methodName);case SuggestEvaluationDefaultsOutcomeDto_Failure() when failure != null:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( TestTypeDto? testType,  String? methodName)  success,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case SuggestEvaluationDefaultsOutcomeDto_Success():
return success(_that.testType,_that.methodName);case SuggestEvaluationDefaultsOutcomeDto_Failure():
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( TestTypeDto? testType,  String? methodName)?  success,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case SuggestEvaluationDefaultsOutcomeDto_Success() when success != null:
return success(_that.testType,_that.methodName);case SuggestEvaluationDefaultsOutcomeDto_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class SuggestEvaluationDefaultsOutcomeDto_Success extends SuggestEvaluationDefaultsOutcomeDto {
  const SuggestEvaluationDefaultsOutcomeDto_Success({this.testType, this.methodName}): super._();
  

 final  TestTypeDto? testType;
 final  String? methodName;

/// Create a copy of SuggestEvaluationDefaultsOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWith<SuggestEvaluationDefaultsOutcomeDto_Success> get copyWith => _$SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWithImpl<SuggestEvaluationDefaultsOutcomeDto_Success>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SuggestEvaluationDefaultsOutcomeDto_Success&&(identical(other.testType, testType) || other.testType == testType)&&(identical(other.methodName, methodName) || other.methodName == methodName));
}


@override
int get hashCode {
    return Object.hash(runtimeType,testType,methodName);
}

@override
String toString() {
    return 'SuggestEvaluationDefaultsOutcomeDto.success(testType: $testType, methodName: $methodName)';
}


}

/// @nodoc
abstract mixin class $SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWith<$Res> implements $SuggestEvaluationDefaultsOutcomeDtoCopyWith<$Res> {
  factory $SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWith(SuggestEvaluationDefaultsOutcomeDto_Success value, $Res Function(SuggestEvaluationDefaultsOutcomeDto_Success) _then) = _$SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWithImpl;
@useResult
$Res call({
 TestTypeDto? testType, String? methodName
});




}
/// @nodoc
class _$SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWithImpl<$Res>
    implements $SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWith<$Res> {
  _$SuggestEvaluationDefaultsOutcomeDto_SuccessCopyWithImpl(this._self, this._then);

  final SuggestEvaluationDefaultsOutcomeDto_Success _self;
  final $Res Function(SuggestEvaluationDefaultsOutcomeDto_Success) _then;

/// Create a copy of SuggestEvaluationDefaultsOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? testType = freezed,Object? methodName = freezed,}) {
  return _then(SuggestEvaluationDefaultsOutcomeDto_Success(
testType: freezed == testType ? _self.testType : testType // ignore: cast_nullable_to_non_nullable
as TestTypeDto?,methodName: freezed == methodName ? _self.methodName : methodName // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

/// @nodoc


class SuggestEvaluationDefaultsOutcomeDto_Failure extends SuggestEvaluationDefaultsOutcomeDto {
  const SuggestEvaluationDefaultsOutcomeDto_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of SuggestEvaluationDefaultsOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SuggestEvaluationDefaultsOutcomeDto_FailureCopyWith<SuggestEvaluationDefaultsOutcomeDto_Failure> get copyWith => _$SuggestEvaluationDefaultsOutcomeDto_FailureCopyWithImpl<SuggestEvaluationDefaultsOutcomeDto_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SuggestEvaluationDefaultsOutcomeDto_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'SuggestEvaluationDefaultsOutcomeDto.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $SuggestEvaluationDefaultsOutcomeDto_FailureCopyWith<$Res> implements $SuggestEvaluationDefaultsOutcomeDtoCopyWith<$Res> {
  factory $SuggestEvaluationDefaultsOutcomeDto_FailureCopyWith(SuggestEvaluationDefaultsOutcomeDto_Failure value, $Res Function(SuggestEvaluationDefaultsOutcomeDto_Failure) _then) = _$SuggestEvaluationDefaultsOutcomeDto_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$SuggestEvaluationDefaultsOutcomeDto_FailureCopyWithImpl<$Res>
    implements $SuggestEvaluationDefaultsOutcomeDto_FailureCopyWith<$Res> {
  _$SuggestEvaluationDefaultsOutcomeDto_FailureCopyWithImpl(this._self, this._then);

  final SuggestEvaluationDefaultsOutcomeDto_Failure _self;
  final $Res Function(SuggestEvaluationDefaultsOutcomeDto_Failure) _then;

/// Create a copy of SuggestEvaluationDefaultsOutcomeDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(SuggestEvaluationDefaultsOutcomeDto_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
